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
        a3134::{packets::inbound::PlayingDevicePacket, structures::PlayingDevice},
        common::{
            modules::ModuleCollection,
            packet::{self, inbound::TryToPacket},
            packet_manager::PacketHandler,
            settings_manager::{SettingHandler, SettingHandlerError, SettingHandlerResult},
            structures::DualConnections,
        },
    },
    macros::enum_subset,
};

enum_subset!(
    SettingId,
    #[derive(EnumIter, EnumString)]
    enum PlayingDeviceSetting {
        DualConnectionsPlayingDevice,
    }
);

impl<T> ModuleCollection<T>
where
    T: Has<PlayingDevice> + Has<DualConnections> + Clone + Send + Sync + 'static,
{
    pub fn add_a3134_playing_device(&mut self) {
        self.setting_manager
            .add_handler(CategoryId::DualConnections, PlayingDeviceSettingHandler);
        self.packet_handlers.set_handler(
            PlayingDevicePacket::COMMAND,
            Box::new(PlayingDevicePacketHandler),
        );
    }
}

struct PlayingDeviceSettingHandler;

#[async_trait]
impl<T> SettingHandler<T> for PlayingDeviceSettingHandler
where
    T: Has<PlayingDevice> + Has<DualConnections> + Send,
{
    fn settings(&self) -> Vec<SettingId> {
        PlayingDeviceSetting::iter().map(Into::into).collect()
    }

    /// Nothing while no device is playing
    fn get(&self, state: &T, setting_id: &SettingId) -> Option<Setting> {
        let _: PlayingDeviceSetting = (*setting_id).try_into().ok()?;
        let playing_device: &PlayingDevice = state.get();
        let dual_connections: &DualConnections = state.get();
        let mac_address = playing_device.0?;
        let device = dual_connections
            .devices
            .iter()
            .find(|device| device.is_connected && device.mac_address == mac_address)?;
        Some(Setting::Information {
            value: mac_address.to_string(),
            translated_value: device.name.clone(),
        })
    }

    async fn set(
        &self,
        _state: &mut T,
        _setting_id: &SettingId,
        _value: Value,
    ) -> SettingHandlerResult<()> {
        Err(SettingHandlerError::ReadOnly)
    }
}

struct PlayingDevicePacketHandler;

#[async_trait]
impl<T> PacketHandler<T> for PlayingDevicePacketHandler
where
    T: Has<PlayingDevice> + Send + Sync,
{
    async fn handle_packet(
        &self,
        state: &watch::Sender<T>,
        packet: &packet::Inbound,
    ) -> device::Result<()> {
        let packet: PlayingDevicePacket = packet.try_to_packet()?;
        state.send_if_modified(|state| {
            let playing_device = state.get_mut();
            let is_changed = *playing_device != packet.0;
            *playing_device = packet.0;
            is_changed
        });
        Ok(())
    }
}
