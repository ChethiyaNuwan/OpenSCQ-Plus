use openscq30_lib_macros::Has;

use crate::devices::soundcore::{
    a3134::{
        packets::inbound::{A3134StateUpdatePacket, ButtonLightPacket, PlayingDevicePacket},
        structures::{
            self, A3134EqualizerConfiguration, A3134FirmwareVersion, Auracast, BassUp, ButtonLight,
            EqualizerBandTuning, Lights, PlayPausePending, PlayingDevice, PowerOffPending, Volume,
        },
    },
    common::{
        state::Update,
        structures::{
            AutoPowerOff, DualConnections, DualConnectionsDevice, SerialNumber, SingleBattery,
            VoicePrompt,
        },
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Has)]
pub struct A3134State {
    volume: Volume,
    battery: SingleBattery,
    voice_prompt: VoicePrompt,
    auto_power_off: AutoPowerOff,
    firmware_version: A3134FirmwareVersion,
    serial_number: SerialNumber,
    bass_up: BassUp,
    equalizer_configuration: A3134EqualizerConfiguration,
    equalizer_band_tuning: EqualizerBandTuning,
    lights: Lights,
    dual_connections: DualConnections,
    playing_device: PlayingDevice,
    auracast: Auracast,
    #[has(maybe)]
    button_light: Option<ButtonLight>,
    play_pause_pending: PlayPausePending,
    power_off_pending: PowerOffPending,
}

impl A3134State {
    pub fn new(
        packet: A3134StateUpdatePacket,
        button_light: Option<ButtonLightPacket>,
        dual_connections_devices: Vec<DualConnectionsDevice>,
        playing_device: PlayingDevicePacket,
    ) -> Self {
        let A3134StateUpdatePacket {
            volume,
            battery,
            voice_prompt,
            auto_power_off,
            firmware_version,
            serial_number,
            bass_up,
            equalizer_configuration,
            equalizer_band_tuning,
            lights,
            dual_connections_enabled,
            auracast,
        } = packet;
        Self {
            volume,
            battery,
            voice_prompt,
            auto_power_off,
            firmware_version,
            serial_number,
            bass_up,
            equalizer_configuration: structures::effective_equalizer_configuration(
                equalizer_configuration,
            ),
            equalizer_band_tuning,
            lights,
            dual_connections: DualConnections {
                is_enabled: dual_connections_enabled,
                devices: dual_connections_devices,
            },
            playing_device: playing_device.0,
            auracast,
            button_light: button_light.map(|packet| packet.0),
            play_pause_pending: PlayPausePending::default(),
            power_off_pending: PowerOffPending::default(),
        }
    }
}

impl Update<A3134StateUpdatePacket> for A3134State {
    fn update(&mut self, partial: A3134StateUpdatePacket) {
        let button_light = self.button_light.map(ButtonLightPacket);
        // these are only sent in packets of their own
        let dual_connections_devices = std::mem::take(&mut self.dual_connections.devices);
        let playing_device = PlayingDevicePacket(self.playing_device);
        *self = Self::new(
            partial,
            button_light,
            dual_connections_devices,
            playing_device,
        );
    }
}
