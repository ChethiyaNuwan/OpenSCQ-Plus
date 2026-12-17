use std::sync::Arc;

use async_trait::async_trait;
use openscq30_lib_has::Has;
use strum::{EnumIter, EnumString, IntoEnumIterator};
use tokio::sync::watch;

use crate::{
    api::{
        device,
        settings::{CategoryId, Setting, SettingId, Value},
    },
    devices::soundcore::{
        a3134::{packets::outbound::power_off, structures::PowerOffPending},
        common::{
            modules::ModuleCollection,
            packet::PacketIOController,
            settings_manager::{SettingHandler, SettingHandlerResult},
            state_modifier::StateModifier,
        },
    },
    macros::enum_subset,
};

enum_subset!(
    SettingId,
    #[derive(EnumIter, EnumString)]
    enum PowerOffSetting {
        PowerOff,
    }
);

impl<T> ModuleCollection<T>
where
    T: Has<PowerOffPending> + Clone + Send + Sync + 'static,
{
    pub fn add_a3134_power_off(&mut self, packet_io: Arc<PacketIOController>) {
        self.setting_manager
            .add_handler(CategoryId::Miscellaneous, PowerOffSettingHandler);
        self.state_modifiers
            .push(Box::new(PowerOffStateModifier { packet_io }));
    }
}

struct PowerOffSettingHandler;

#[async_trait]
impl<T> SettingHandler<T> for PowerOffSettingHandler
where
    T: Has<PowerOffPending> + Send,
{
    fn settings(&self) -> Vec<SettingId> {
        PowerOffSetting::iter().map(Into::into).collect()
    }

    fn get(&self, _state: &T, setting_id: &SettingId) -> Option<Setting> {
        let _: PowerOffSetting = (*setting_id).try_into().ok()?;
        Some(Setting::Action)
    }

    async fn set(
        &self,
        state: &mut T,
        _setting_id: &SettingId,
        _value: Value,
    ) -> SettingHandlerResult<()> {
        *state.get_mut() = PowerOffPending(true);
        Ok(())
    }
}

struct PowerOffStateModifier {
    packet_io: Arc<PacketIOController>,
}

#[async_trait]
impl<T> StateModifier<T> for PowerOffStateModifier
where
    T: Has<PowerOffPending> + Clone + Send + Sync,
{
    async fn move_to_state(
        &self,
        state_sender: &watch::Sender<T>,
        target_state: &T,
    ) -> device::Result<()> {
        if *target_state.get() == PowerOffPending(true) {
            self.packet_io.send_with_response(&power_off()).await?;
            state_sender.send_modify(|state| *state.get_mut() = PowerOffPending(false));
        }
        Ok(())
    }
}
