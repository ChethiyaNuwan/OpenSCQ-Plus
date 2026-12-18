use nom::{
    IResult, Parser,
    bytes::complete::take,
    combinator::{map, opt},
    error::{ContextError, ParseError, context},
    multi::count,
    number::complete::le_u8,
};

use crate::devices::soundcore::{
    a3134::{
        state::A3134State,
        structures::{
            self, A3134EqualizerConfiguration, A3134FirmwareVersion, Auracast, BassUp, ButtonLight,
            EqualizerBandTuning, Lights, PlayingDevice, Volume,
        },
    },
    common::{
        macros::state_update_packet_module,
        packet::{self, Command, inbound::FromPacketBody, outbound::ToPacket, parsing::take_bool},
        structures::{AutoPowerOff, SerialNumber, SingleBattery, VoicePrompt},
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct A3134StateUpdatePacket {
    pub volume: Volume,
    pub battery: SingleBattery,
    pub voice_prompt: VoicePrompt,
    pub auto_power_off: AutoPowerOff,
    pub firmware_version: A3134FirmwareVersion,
    pub serial_number: SerialNumber,
    pub bass_up: BassUp,
    pub equalizer_configuration: A3134EqualizerConfiguration,
    pub equalizer_band_tuning: EqualizerBandTuning,
    pub lights: Lights,
    pub dual_connections_enabled: bool,
    pub auracast: Auracast,
}

impl FromPacketBody for A3134StateUpdatePacket {
    type DirectionMarker = packet::InboundMarker;

    fn take<'a, E: ParseError<&'a [u8]> + ContextError<&'a [u8]>>(
        input: &'a [u8],
    ) -> IResult<&'a [u8], Self, E> {
        context(
            "a3134 state update packet",
            map(
                (
                    map(le_u8, Volume),
                    SingleBattery::take,
                    take(1usize), // unknown
                    VoicePrompt::take,
                    AutoPowerOff::take,
                    A3134FirmwareVersion::take,
                    SerialNumber::take,
                    BassUp::take,
                    take(4usize), // unknown
                    structures::take_equalizer_configuration,
                    take(4usize), // unknown
                    Lights::take,
                    // Followed by 2 more bytes on firmware 03.12
                    opt((take_bool, Auracast::take)),
                ),
                |(
                    volume,
                    battery,
                    _unknown1,
                    voice_prompt,
                    auto_power_off,
                    firmware_version,
                    serial_number,
                    bass_up,
                    _unknown2,
                    (equalizer_configuration, equalizer_band_tuning),
                    _unknown3,
                    lights,
                    dual_connections_and_auracast,
                )| {
                    let (dual_connections_enabled, auracast) =
                        dual_connections_and_auracast.unwrap_or_default();
                    Self {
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
                    }
                },
            ),
        )
        .parse_complete(input)
    }
}

impl ToPacket for A3134StateUpdatePacket {
    type DirectionMarker = packet::InboundMarker;

    fn command(&self) -> Command {
        packet::inbound::STATE_COMMAND
    }

    fn body(&self) -> Vec<u8> {
        [self.volume.0]
            .into_iter()
            .chain(self.battery.bytes())
            .chain([0]) // unknown
            .chain(self.voice_prompt.bytes())
            .chain(self.auto_power_off.bytes())
            .chain(self.firmware_version.bytes())
            .chain(self.serial_number.bytes())
            .chain(self.bass_up.bytes())
            .chain([49, 255, 255, 255]) // unknown
            .chain([self.equalizer_configuration.preset_id() as u8])
            .chain(structures::equalizer_band_bytes(
                &self.equalizer_configuration,
                self.equalizer_band_tuning,
            ))
            .chain([0, 0, 0, 86]) // unknown
            .chain(self.lights.bytes())
            .chain([self.dual_connections_enabled.into()])
            .chain(self.auracast.bytes())
            .chain([0, 0]) // unknown
            .collect()
    }
}

state_update_packet_module!(A3134State, A3134StateUpdatePacket);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ButtonLightPacket(pub ButtonLight);

impl ButtonLightPacket {
    pub const COMMAND: Command = Command([0x10, 0x93]);
}

impl FromPacketBody for ButtonLightPacket {
    type DirectionMarker = packet::InboundMarker;

    fn take<'a, E: ParseError<&'a [u8]> + ContextError<&'a [u8]>>(
        input: &'a [u8],
    ) -> IResult<&'a [u8], Self, E> {
        context(
            "a3134 button light packet",
            map(le_u8, |brightness| Self(ButtonLight(brightness > 0))),
        )
        .parse_complete(input)
    }
}

impl ToPacket for ButtonLightPacket {
    type DirectionMarker = packet::InboundMarker;

    fn command(&self) -> Command {
        Self::COMMAND
    }

    fn body(&self) -> Vec<u8> {
        vec![self.0.brightness()]
    }
}

/// Sent when a device starts or stops playing, and when asked for
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayingDevicePacket(pub PlayingDevice);

impl PlayingDevicePacket {
    pub const COMMAND: Command = Command([0x0b, 0x02]);
}

impl FromPacketBody for PlayingDevicePacket {
    type DirectionMarker = packet::InboundMarker;

    fn take<'a, E: ParseError<&'a [u8]> + ContextError<&'a [u8]>>(
        input: &'a [u8],
    ) -> IResult<&'a [u8], Self, E> {
        context("a3134 playing device packet", |input| {
            let (input, is_playing) = take_bool(input)?;
            // the address is left out while nothing is playing
            if !is_playing {
                return Ok((input, Self::default()));
            }
            map(count(le_u8, 6), |address| {
                let address = <[u8; 6]>::try_from(address).expect("exactly 6 were taken");
                Self(PlayingDevice(Some(address.into())))
            })
            .parse_complete(input)
        })
        .parse_complete(input)
    }
}

impl ToPacket for PlayingDevicePacket {
    type DirectionMarker = packet::InboundMarker;

    fn command(&self) -> Command {
        Self::COMMAND
    }

    fn body(&self) -> Vec<u8> {
        match self.0.0 {
            Some(mac_address) => [1].into_iter().chain(mac_address.into_array()).collect(),
            None => vec![0],
        }
    }
}
