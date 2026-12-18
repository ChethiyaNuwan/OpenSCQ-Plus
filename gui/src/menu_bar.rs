//! The panel in the macOS menu bar, for the controls used most while the window is out of the way

use std::{borrow::Cow, cell::RefCell, sync::Arc};

use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSApplication, NSButton, NSControlStateValueOff, NSControlStateValueOn, NSImage, NSMenu,
    NSMenuDelegate, NSMenuItem, NSSlider, NSStatusBar, NSStatusItem, NSTextField,
    NSVariableStatusItemLength, NSView,
};
use objc2_foundation::{NSData, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use openscq30_i18n::Translate;
use openscq30_lib::{
    device::OpenSCQ30Device,
    settings::{Setting, SettingId, Value},
};
use tokio::{runtime::Handle, sync::mpsc::UnboundedSender};

use crate::{
    device_settings::battery_summary,
    fl,
    media::{self, MediaKey},
    stage,
};

type Device = Arc<dyn OpenSCQ30Device + Send + Sync>;

fn check(on: bool) -> objc2_app_kit::NSControlStateValue {
    if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    }
}

/// What the app has to do, since the panel can't
#[derive(Debug, Clone, Copy)]
pub enum Command {
    Open,
    Quit,
    MediaNotAllowed,
}

/// The controls shown in the panel, if the device has them
const SOUND_TOGGLES: [SettingId; 2] = [SettingId::BassUp, SettingId::Auracast];
const LIGHT_TOGGLES: [SettingId; 2] = [SettingId::LightsEnabled, SettingId::ButtonLight];
const SLIDERS: [SettingId; 2] = [SettingId::Volume, SettingId::LightsBrightness];
const WIDTH: f64 = 240.0;

struct Ivars {
    device: RefCell<Option<Device>>,
    runtime: Handle,
    commands: UnboundedSender<Command>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this does not implement Drop
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Target;

    // SAFETY: NSObjectProtocol has no safety requirements
    unsafe impl NSObjectProtocol for Target {}

    // SAFETY: the signature matches the one of the protocol
    unsafe impl NSMenuDelegate for Target {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            self.fill(menu);
        }
    }

    impl Target {
        #[unsafe(method(previousTrack:))]
        fn previous_track(&self, _sender: Option<&AnyObject>) {
            self.press(MediaKey::Previous);
        }

        #[unsafe(method(playPause:))]
        fn play_pause(&self, _sender: Option<&AnyObject>) {
            self.press(MediaKey::PlayPause);
        }

        #[unsafe(method(nextTrack:))]
        fn next_track(&self, _sender: Option<&AnyObject>) {
            self.press(MediaKey::Next);
        }

        #[unsafe(method(slide:))]
        fn slide(&self, sender: &NSSlider) {
            if let Some(id) = SLIDERS.get(sender.tag() as usize) {
                self.set(*id, (sender.doubleValue().round() as i32).into());
            }
        }

        #[unsafe(method(pickEffect:))]
        fn pick_effect(&self, sender: &NSMenuItem) {
            let effect = self
                .effects()
                .and_then(|(options, _, _)| options.into_iter().nth(sender.tag() as usize));
            if let Some(effect) = effect {
                self.set(SettingId::LightsMode, Cow::<str>::Owned(effect).into());
            }
        }

        #[unsafe(method(toggle:))]
        fn toggle(&self, sender: &NSMenuItem) {
            let toggles = SOUND_TOGGLES.iter().chain(&LIGHT_TOGGLES);
            if let Some(id) = toggles.into_iter().nth(sender.tag() as usize) {
                self.set(*id, (sender.state() != NSControlStateValueOn).into());
            }
        }

        #[unsafe(method(openApp:))]
        fn open_app(&self, _sender: Option<&AnyObject>) {
            _ = self.ivars().commands.send(Command::Open);
        }

        #[unsafe(method(quitApp:))]
        fn quit_app(&self, _sender: Option<&AnyObject>) {
            _ = self.ivars().commands.send(Command::Quit);
        }
    }
);

impl Target {
    fn press(&self, key: MediaKey) {
        if media::press(key).is_err() {
            _ = self.ivars().commands.send(Command::MediaNotAllowed);
        }
    }

    fn set(&self, id: SettingId, value: Value) {
        let Some(device) = self.ivars().device.borrow().clone() else {
            return;
        };
        self.ivars().runtime.spawn(async move {
            if let Err(err) = device.set_setting_values(vec![(id, value)]).await {
                tracing::warn!("menu bar could not set {id:?}: {err:?}");
            }
        });
    }

    fn item(&self, title: &str, action: Option<objc2::runtime::Sel>) -> Retained<NSMenuItem> {
        // SAFETY: the actions are methods of this class, which take one argument
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                action,
                &NSString::from_str(""),
            )
        };
        if action.is_some() {
            // SAFETY: the target lives as long as the menu bar item
            unsafe { item.setTarget(Some(self)) };
        }
        item
    }

    /// A menu item holding controls, which stays open while they are used
    fn view_item(&self, height: f64, views: &[&NSView]) -> Retained<NSMenuItem> {
        let container = NSView::initWithFrame(
            NSView::alloc(self.mtm()),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, height)),
        );
        for view in views {
            container.addSubview(view);
        }
        let item = self.item("", None);
        item.setView(Some(&container));
        item
    }

    fn media_buttons(&self) -> Retained<NSMenuItem> {
        let buttons = [
            ("backward.fill", fl!("previous-track"), sel!(previousTrack:)),
            ("playpause.fill", fl!("play-pause"), sel!(playPause:)),
            ("forward.fill", fl!("next-track"), sel!(nextTrack:)),
        ]
        .into_iter()
        .enumerate()
        .filter_map(|(i, (symbol, name, action))| {
            let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(symbol),
                Some(&NSString::from_str(&name)),
            )?;
            // SAFETY: the action is a method of the target, which takes one argument
            let button = unsafe {
                NSButton::buttonWithImage_target_action(
                    &image,
                    Some(self),
                    Some(action),
                    self.mtm(),
                )
            };
            button.setFrame(NSRect::new(
                NSPoint::new(30.0 + i as f64 * 64.0, 4.0),
                NSSize::new(52.0, 32.0),
            ));
            Some(button)
        })
        .collect::<Vec<_>>();
        let views = buttons
            .iter()
            .map(|button| -> &NSView { button })
            .collect::<Vec<_>>();
        self.view_item(40.0, &views)
    }

    fn slider(&self, tag: usize, id: SettingId) -> Option<Retained<NSMenuItem>> {
        let device = self.ivars().device.borrow().clone()?;
        let Some(Setting::I32Range { setting, value }) = device.setting(&id) else {
            return None;
        };
        let label = NSTextField::labelWithString(&NSString::from_str(&id.translate()), self.mtm());
        label.setFrame(NSRect::new(
            NSPoint::new(16.0, 28.0),
            NSSize::new(WIDTH - 32.0, 18.0),
        ));
        // SAFETY: the action is a method of the target, which takes the slider
        let slider = unsafe {
            NSSlider::sliderWithValue_minValue_maxValue_target_action(
                value.into(),
                (*setting.range.start()).into(),
                (*setting.range.end()).into(),
                Some(self),
                Some(sel!(slide:)),
                self.mtm(),
            )
        };
        slider.setTag(tag as isize);
        // send only when it is released
        slider.setContinuous(false);
        slider.setFrame(NSRect::new(
            NSPoint::new(14.0, 4.0),
            NSSize::new(WIDTH - 28.0, 22.0),
        ));
        Some(self.view_item(50.0, &[&label, &slider]))
    }

    fn add_toggle(&self, menu: &NSMenu, tag: usize, id: SettingId) {
        let device = self.ivars().device.borrow().clone();
        let Some(Setting::Toggle { value }) = device.and_then(|device| device.setting(&id)) else {
            return;
        };
        let item = self.item(&id.translate(), Some(sel!(toggle:)));
        item.setTag(tag as isize);
        item.setState(check(value));
        menu.addItem(&item);
    }

    /// The light effects, their names, and the current one
    fn effects(&self) -> Option<(Vec<String>, Vec<String>, String)> {
        let device = self.ivars().device.borrow().clone()?;
        match device.setting(&SettingId::LightsMode)? {
            Setting::Select { setting, value } => Some((
                setting.options.iter().map(ToString::to_string).collect(),
                setting.localized_options,
                value.into_owned(),
            )),
            _ => None,
        }
    }

    fn effect_menu(&self) -> Option<Retained<NSMenuItem>> {
        let (options, names, current) = self.effects()?;
        let submenu = NSMenu::new(self.mtm());
        for (tag, (option, name)) in options.iter().zip(&names).enumerate() {
            let item = self.item(name, Some(sel!(pickEffect:)));
            item.setTag(tag as isize);
            item.setState(check(*option == current));
            submenu.addItem(&item);
        }
        let item = self.item(&SettingId::LightsMode.translate(), None);
        item.setSubmenu(Some(&submenu));
        // without an action it would be greyed out
        submenu.setAutoenablesItems(true);
        item.setEnabled(true);
        Some(item)
    }

    /// Reads the device each time, so what is shown is never out of date
    fn fill(&self, menu: &NSMenu) {
        menu.removeAllItems();
        let separator = || NSMenuItem::separatorItem(self.mtm());
        let device = self.ivars().device.borrow().clone();
        match &device {
            Some(device) => {
                let name = device.model().translate();
                menu.addItem(&self.item(&name, None));
                if let Some(battery) = battery_summary(device.as_ref()) {
                    menu.addItem(&self.item(&battery, None));
                }
            }
            None => menu.addItem(&self.item(&fl!("no-device-connected"), None)),
        }
        menu.addItem(&separator());
        // playback works without a device
        menu.addItem(&self.media_buttons());

        if device.is_some() {
            if let Some(slider) = self.slider(0, SettingId::Volume) {
                menu.addItem(&slider);
            }
            for (tag, id) in SOUND_TOGGLES.iter().enumerate() {
                self.add_toggle(menu, tag, *id);
            }

            menu.addItem(&separator());
            for (i, id) in LIGHT_TOGGLES.iter().enumerate() {
                self.add_toggle(menu, SOUND_TOGGLES.len() + i, *id);
                // brightness and effect go under the switch for the lights
                if *id == SettingId::LightsEnabled {
                    if let Some(slider) = self.slider(1, SettingId::LightsBrightness) {
                        menu.addItem(&slider);
                    }
                    if let Some(effects) = self.effect_menu() {
                        menu.addItem(&effects);
                    }
                }
            }
        }

        menu.addItem(&separator());
        let open = fl!("open-app", name = stage::APP_NAME);
        menu.addItem(&self.item(&open, Some(sel!(openApp:))));
        let quit = fl!("quit-app", name = stage::APP_NAME);
        menu.addItem(&self.item(&quit, Some(sel!(quitApp:))));
    }
}

/// The item is removed from the menu bar when this is dropped
pub struct MenuBar {
    status_item: Retained<NSStatusItem>,
    target: Retained<Target>,
}

impl MenuBar {
    /// Returns None if not called on the main thread
    pub fn new(runtime: Handle, commands: UnboundedSender<Command>) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let target = Target::alloc(mtm).set_ivars(Ivars {
            device: RefCell::new(None),
            runtime,
            commands,
        });
        // SAFETY: the signature of NSObject's init is correct
        let target: Retained<Target> = unsafe { msg_send![super(target), init] };

        let status_item =
            NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(button) = status_item.button(mtm) {
            let logo = NSData::with_bytes(include_bytes!("../resources/menu-bar.png"));
            match NSImage::initWithData(NSImage::alloc(), &logo) {
                Some(image) => {
                    image.setSize(NSSize::new(30.0, 18.0));
                    // drawn in the color of the menu bar's other icons
                    image.setTemplate(true);
                    button.setImage(Some(&image));
                }
                None => button.setTitle(&NSString::from_str(stage::APP_NAME)),
            }
        }
        let menu = NSMenu::new(mtm);
        menu.setAutoenablesItems(true);
        menu.setDelegate(Some(ProtocolObject::from_ref(&*target)));
        status_item.setMenu(Some(&menu));
        Some(Self {
            status_item,
            target,
        })
    }

    pub fn set_device(&self, device: Option<Device>) {
        self.target.ivars().device.replace(device);
    }
}

impl Drop for MenuBar {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.status_item);
    }
}

/// Puts the app out of sight, from where clicking it in the Dock brings it back
pub fn hide_app() {
    if let Some(mtm) = MainThreadMarker::new() {
        NSApplication::sharedApplication(mtm).hide(None);
    }
}

pub fn show_app() {
    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        app.unhide(None);
        app.activate();
    }
}

pub fn is_app_hidden() -> bool {
    MainThreadMarker::new().is_some_and(|mtm| NSApplication::sharedApplication(mtm).isHidden())
}
