use cosmic::{
    Apply, Element, Task,
    app::ContextDrawer,
    iced::{Length, alignment},
    widget,
};
use openscq30_i18n::Translate;
use openscq30_lib::{
    quick_presets::QuickPresetsHandler,
    settings::{self, Setting, SettingId, Value},
    storage::QuickPreset,
};

use crate::{app::DebugOpenSCQ30Device, fl, handle_soft_error, stage, utils::coalesce_result};

/// A setting's value as a person would say it, rather than as it is stored
fn readable_value(setting: Option<&Setting>, value: &Value) -> String {
    match (setting, value) {
        (_, Value::Bool(true)) => fl!("on"),
        (_, Value::Bool(false)) => fl!("off"),
        (Some(Setting::PresetEqualizerProfileSelect { select, .. }), value) => value
            .try_as_optional_str()
            .ok()
            .flatten()
            .and_then(|selected| select.options.iter().position(|option| option == selected))
            .and_then(|i| select.localized_options.get(i).cloned())
            .unwrap_or_else(|| fl!("none")),
        // stored as whole numbers, shown in dB like on the equalizer's own page
        (Some(Setting::Equalizer { setting, .. }), Value::I16Vec(bands)) => {
            let digits = usize::from(setting.fraction_digits.unsigned_abs());
            let scale = 10f32.powi(i32::from(setting.fraction_digits));
            bands
                .iter()
                .map(|band| format!("{:.digits$}", f32::from(*band) / scale))
                .collect::<Vec<_>>()
                .join(", ")
        }
        _ => settings::localize_value(setting, value),
    }
}

/// Actions rather than settings, so there is nothing for a preset to keep
fn is_action(setting_id: SettingId) -> bool {
    matches!(setting_id, SettingId::PlayPause | SettingId::PowerOff)
}

#[derive(Debug, Clone)]
pub enum Message {
    Warning(String),
    RefreshQuickPresets,
    ShowCreateQuickPresetDialog,
    ActivateQuickPreset(usize),
    EditQuickPreset(usize),
    SetQuickPresets(Vec<QuickPreset>),
    CreateQuickPreset(Option<String>),
    SnapshotQuickPresetSettings(String),
    SetCreateQuickPresetName(String),
    EditQuickPresetToggleField(usize, bool),
    EditQuickPresetClose,
    EditQuickPresetModified,
    ShowDeleteQuickPresetDialog(usize),
    DeleteQuickPreset(String),
    CancelDialog,
}

pub enum Action {
    None,
    Task(Task<Message>),
    FocusTextInput(widget::Id),
    Warning(String),
}

#[derive(Debug, Clone)]
enum Dialog {
    CreateQuickPreset(String),
    DeleteQuickPreset(String),
}

#[derive(Debug)]
pub struct QuickPresetsModel {
    device: DebugOpenSCQ30Device,
    quick_presets_handler: QuickPresetsHandler,
    quick_presets: Option<Vec<QuickPreset>>,
    editing_quick_preset: Option<QuickPreset>,
    dialog: Option<Dialog>,
}

impl QuickPresetsModel {
    pub fn new(
        device: DebugOpenSCQ30Device,
        quick_presets_handler: QuickPresetsHandler,
    ) -> (Self, Task<Message>) {
        let model = Self {
            device,
            quick_presets_handler,
            quick_presets: None,
            editing_quick_preset: None,
            dialog: None,
        };
        let task = model.refresh_quick_presets();
        (model, task)
    }

    pub fn view(&self) -> Element<'_, Message> {
        let Some(quick_presets) = &self.quick_presets else {
            return widget::text(fl!("loading-item", item = fl!("quick-presets"))).into();
        };
        let mut cards = widget::column![widget::text::title3(fl!("quick-presets"))].spacing(12);
        if quick_presets.is_empty() {
            cards =
                cards.push(stage::panel(widget::text::body(fl!("quick-presets-help"))).padding(20));
        }
        for (i, preset) in quick_presets.iter().enumerate() {
            cards = cards.push(Self::card(i, preset));
        }
        cards = cards.push(
            widget::button::standard(fl!("create-quick-preset"))
                .on_press(Message::ShowCreateQuickPresetDialog),
        );
        widget::scrollable(
            cards
                .padding([0, 16, 16, 16])
                .max_width(600)
                .apply(widget::container)
                .center_x(Length::Fill),
        )
        .height(Length::Fill)
        .into()
    }

    /// What the preset changes, with the buttons to use it
    fn card(index: usize, preset: &QuickPreset) -> Element<'_, Message> {
        let changes = preset
            .fields
            .iter()
            .filter(|field| field.is_enabled && !is_action(field.setting_id))
            .map(|field| field.setting_id.translate())
            .collect::<Vec<_>>();
        let icon_button = |icon, name: String, message| {
            widget::tooltip(
                widget::button::icon(widget::icon::from_name(icon)).on_press(message),
                widget::text::body(name),
                widget::tooltip::Position::Top,
            )
        };
        stage::panel(
            widget::column![
                widget::row![
                    widget::text::title4(&preset.name).width(Length::Fill),
                    icon_button(
                        "edit-symbolic",
                        fl!("edit"),
                        Message::EditQuickPreset(index)
                    ),
                    icon_button(
                        "edit-delete-symbolic",
                        fl!("delete"),
                        Message::ShowDeleteQuickPresetDialog(index)
                    ),
                ]
                .align_y(alignment::Vertical::Center),
                widget::text::body(if changes.is_empty() {
                    fl!("quick-preset-changes-nothing")
                } else {
                    changes.join(", ")
                }),
                widget::button::suggested(fl!("activate"))
                    .on_press(Message::ActivateQuickPreset(index)),
            ]
            .spacing(12),
        )
        .padding(20)
        .into()
    }

    pub fn dialog(&self) -> Option<Element<'_, Message>> {
        self.dialog.as_ref().map(|dialog| match dialog {
            Dialog::CreateQuickPreset(name) => widget::dialog()
                .title(fl!("create-quick-preset"))
                .control(
                    widget::text_input(fl!("name"), name)
                        .id(widget::Id::new("create-quick-preset-name"))
                        .on_input(Message::SetCreateQuickPresetName)
                        .on_submit(|name| Message::CreateQuickPreset(Some(name))),
                )
                .primary_action(
                    widget::button::suggested(fl!("create"))
                        .on_press(Message::CreateQuickPreset(None)),
                )
                .secondary_action(
                    widget::button::destructive(fl!("cancel")).on_press(Message::CancelDialog),
                )
                .into(),
            Dialog::DeleteQuickPreset(name) => widget::dialog()
                .title(fl!("delete-quick-preset"))
                .body(fl!("delete-confirm", name = name))
                .primary_action(
                    widget::button::destructive(fl!("delete"))
                        .on_press(Message::DeleteQuickPreset(name.to_owned())),
                )
                .secondary_action(
                    widget::button::text(fl!("cancel")).on_press(Message::CancelDialog),
                )
                .into(),
        })
    }

    pub fn context_drawer(&self) -> Option<ContextDrawer<'_, Message>> {
        self.editing_quick_preset
            .as_ref()
            .map(|editing_quick_preset| ContextDrawer {
                title: Some(editing_quick_preset.name.as_str().into()),
                actions: None,
                header: None,
                content: widget::column(
                    editing_quick_preset
                        .fields
                        .iter()
                        // the index is that of the preset's field, so filter after numbering
                        .enumerate()
                        .filter(|(_, field)| !is_action(field.setting_id))
                        .map(|(i, field)| {
                            stage::panel(
                                widget::row![
                                    widget::column![
                                        widget::text::heading(field.setting_id.translate()),
                                        widget::text::body(readable_value(
                                            self.device.setting(&field.setting_id).as_ref(),
                                            &field.value,
                                        )),
                                    ]
                                    .width(Length::Fill),
                                    widget::toggler(field.is_enabled).on_toggle(move |enabled| {
                                        Message::EditQuickPresetToggleField(i, enabled)
                                    }),
                                ]
                                .spacing(12)
                                .align_y(alignment::Vertical::Center),
                            )
                            .into()
                        }),
                )
                .spacing(8)
                .push(
                    widget::button::standard(fl!("overwrite-with-current-settings")).on_press(
                        Message::SnapshotQuickPresetSettings(editing_quick_preset.name.to_owned()),
                    ),
                )
                .into(),
                footer: None,
                on_close: Message::EditQuickPresetClose,
            })
    }

    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::Warning(text) => Action::Warning(text),
            Message::RefreshQuickPresets => Action::Task(self.refresh_quick_presets()),
            Message::ActivateQuickPreset(index) => {
                let Some(name) = self
                    .quick_presets
                    .as_ref()
                    .and_then(|presets| presets.get(index))
                    .map(|preset| preset.name.clone())
                else {
                    return Action::None;
                };
                let device = self.device.0.clone();
                let quick_presets_handler = self.quick_presets_handler.clone();
                Action::Task(
                    Task::future(async move {
                        quick_presets_handler
                            .activate(device.as_ref(), name)
                            .await
                            .map_err(handle_soft_error!())?;
                        Ok(Message::RefreshQuickPresets)
                    })
                    .map(coalesce_result),
                )
            }
            Message::EditQuickPreset(index) => {
                self.editing_quick_preset = self
                    .quick_presets
                    .as_ref()
                    .and_then(|presets| presets.get(index))
                    .cloned();
                Action::None
            }
            Message::SetQuickPresets(quick_presets) => {
                if let Some(editing_quick_preset) = &self.editing_quick_preset {
                    self.editing_quick_preset = quick_presets
                        .iter()
                        .find(|preset| preset.name == editing_quick_preset.name)
                        .cloned();
                }
                self.quick_presets = Some(quick_presets);
                Action::None
            }
            Message::ShowCreateQuickPresetDialog => {
                self.dialog = Some(Dialog::CreateQuickPreset(String::new()));
                Action::FocusTextInput(widget::Id::new("create-quick-preset-name"))
            }
            Message::SetCreateQuickPresetName(name) => {
                self.dialog = Some(Dialog::CreateQuickPreset(name));
                Action::None
            }
            Message::CreateQuickPreset(override_name) => {
                let Some(Dialog::CreateQuickPreset(name)) = self.dialog.take() else {
                    return Action::None;
                };
                let name = override_name.unwrap_or(name);

                let device = self.device.clone();
                let quick_presets_handler = self.quick_presets_handler.clone();
                Action::Task(
                    Task::future(async move {
                        quick_presets_handler
                            .save(device.as_ref(), name)
                            .await
                            .map_err(handle_soft_error!())?;
                        Ok(Message::RefreshQuickPresets)
                    })
                    .map(coalesce_result),
                )
            }
            Message::ShowDeleteQuickPresetDialog(index) => {
                if let Some(quick_presets) = &self.quick_presets {
                    self.dialog = quick_presets
                        .get(index)
                        .map(|preset| Dialog::DeleteQuickPreset(preset.name.to_owned()));
                }
                Action::None
            }
            Message::DeleteQuickPreset(name) => {
                self.dialog = None;
                let quick_presets_handler = self.quick_presets_handler.clone();
                let device = self.device.clone();
                Action::Task(
                    Task::future(async move {
                        quick_presets_handler
                            .delete(device.as_ref(), name)
                            .await
                            .map_err(handle_soft_error!())?;
                        Ok(Message::RefreshQuickPresets)
                    })
                    .map(coalesce_result),
                )
            }
            Message::SnapshotQuickPresetSettings(name) => {
                let device = self.device.clone();
                let quick_presets_handler = self.quick_presets_handler.clone();
                Action::Task(
                    Task::future(async move {
                        quick_presets_handler
                            .save(device.as_ref(), name)
                            .await
                            .map_err(handle_soft_error!())?;
                        Ok(Message::RefreshQuickPresets)
                    })
                    .map(coalesce_result),
                )
            }
            Message::EditQuickPresetToggleField(field_index, is_enabled) => {
                if let Some(preset) = &mut self.editing_quick_preset {
                    let preset_name = preset.name.to_owned();

                    // eagerly update the dispalyed value. ideally we would revert back to
                    // what it was if the returned future fails.
                    let field = &mut preset.fields[field_index];
                    field.is_enabled = is_enabled;

                    let setting_id = field.setting_id;
                    let device = self.device.clone();
                    let quick_presets_handler = self.quick_presets_handler.clone();
                    return Action::Task(
                        Task::future(async move {
                            quick_presets_handler
                                .toggle_field(device.as_ref(), preset_name, setting_id, is_enabled)
                                .await
                                .map_err(handle_soft_error!())?;
                            Ok(Message::EditQuickPresetModified)
                        })
                        .map(coalesce_result),
                    );
                }
                Action::None
            }
            Message::EditQuickPresetClose => {
                self.editing_quick_preset = None;
                Action::None
            }
            Message::EditQuickPresetModified => {
                // TODO either modify in place instead of re-fetching all presets, or fetch only the modified preset
                let quick_presets_handler = self.quick_presets_handler.clone();
                let device = self.device.clone();
                Action::Task(
                    Task::future(async move {
                        quick_presets_handler
                            .quick_presets(device.as_ref())
                            .await
                            .map(Message::SetQuickPresets)
                            .map_err(handle_soft_error!())
                    })
                    .map(coalesce_result),
                )
            }
            Message::CancelDialog => {
                self.close_dialog();
                Action::None
            }
        }
    }

    fn refresh_quick_presets(&self) -> Task<Message> {
        let device = self.device.clone();
        let quick_presets_handler = self.quick_presets_handler.clone();
        Task::future(async move {
            quick_presets_handler
                .quick_presets(device.as_ref())
                .await
                .map(Message::SetQuickPresets)
                .map_err(handle_soft_error!())
        })
        .map(coalesce_result)
    }

    pub fn close_dialog(&mut self) {
        self.dialog = None;
    }
}
