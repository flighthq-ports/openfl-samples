#[derive(Clone, Copy)]
pub enum Sound {
    Theme,
    Match3,
    Match4,
    Match5,
}

pub use backend::Sounds;

#[cfg(not(feature = "sound"))]
mod backend {
    use super::Sound;

    /// Silent: build with `--features sound` to hear the game.
    pub struct Sounds;

    impl Sounds {
        pub fn new(_audible: bool) -> Self {
            Self
        }

        pub fn play(&self, _sound: Sound) {}

        pub fn update(&mut self) {}
    }
}

#[cfg(feature = "sound")]
mod backend {
    use flight_host_audio_codecs::*;
    use flight_host_sdl::*;
    use flight_sdk::*;

    use super::Sound;

    /// `None` when the game should be silent or the machine has no usable audio device.
    pub struct Sounds(Option<Output>);

    struct Output {
        device: AudioDeviceHandle,
        host: SdlServiceHost,
        resources: [Ref<AudioResource>; 4],
    }

    impl Sounds {
        pub fn new(audible: bool) -> Self {
            Self(audible.then(Output::open).flatten())
        }

        pub fn play(&self, sound: Sound) {
            let Some(output) = &self.0 else { return };
            let capabilities = get_sdl_service_audio_capabilities(&output.host);
            if let Some(backend) = &capabilities.device {
                let resource = &output.resources[sound as usize];
                play_audio_resource(backend, output.device, resource, None);
            }
        }

        pub fn update(&mut self) {
            if let Some(output) = &mut self.0 {
                // A lost audio device should not take the game down with it.
                let _ = pump_sdl_service_host(&mut output.host);
            }
        }
    }

    impl Output {
        fn open() -> Option<Self> {
            let storage = std::env::temp_dir().join("flight-pirate-pig");
            let options = create_sdl_service_host_options(storage, "pirate-pig");
            let host = match create_sdl_service_host(&options) {
                Ok(host) => host,
                Err(failure) => {
                    eprintln!("no sound: {}", explain_sdl_service_failure(&failure));
                    return None;
                }
            };
            let backend = get_sdl_service_audio_capabilities(&host).device.as_ref()?;
            let device = (backend.create_device)(44_100.0);

            let codecs = create_audio_codecs_host(None).expect("default codec options are valid");
            let decode = |ogg: &[u8]| {
                let buffer = decode_audio_with_audio_codecs_host(&codecs, ogg, "audio/ogg", None);
                create_audio_resource(Some(buffer.expect("decode an embedded sound")))
            };
            let resources = [
                decode(include_bytes!("../../../assets/sounds/theme.ogg")),
                decode(include_bytes!("../../../assets/sounds/sound3.ogg")),
                decode(include_bytes!("../../../assets/sounds/sound4.ogg")),
                decode(include_bytes!("../../../assets/sounds/sound5.ogg")),
            ];
            Some(Self {
                device,
                host,
                resources,
            })
        }
    }
}
