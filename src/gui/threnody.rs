use std::{collections::HashMap, sync::{Arc, OnceLock}, thread::spawn};

use kittyaudio::{Mixer, Sound, SoundHandle, include_sound};

use crate::gui::Gui;

pub const IS_MOBILE: bool = cfg!(target_os = "android") || cfg!(target_os = "ios");

pub struct Threnody {
    mixer: Mixer,
    previous_sound_handles: HashMap<&'static str, SoundHandle>,
}

impl Default for Threnody {
    fn default() -> Self {
        let mixer = Mixer::new();
        mixer.init();
        Self {
            mixer,
            previous_sound_handles: HashMap::new(),
        }
    }
}

impl Threnody {
    fn play_sound_effect(&mut self, id: &'static str, sound: Sound, stop_previous: bool) {
        if stop_previous {
            if let Some(previous) = self.previous_sound_handles.remove(id) {
                previous.guard().seek_to_end();
            }
        }

        let handle = self.mixer.play(sound);
        if stop_previous {
            self.previous_sound_handles.insert(id, handle);
        }
    }
}

macro_rules! sounds {
    ($($static:ident = $func:ident ($stop_previous:literal) => $code:expr)*) => {
        $(
            static $static: OnceLock<Arc<Sound>> = OnceLock::new();
            #[inline]
            fn $func() -> Arc<Sound> {
                $static.get_or_init(|| {
                    Arc::new($code)
                }).clone()
            }
        )*

        impl Gui {
            $(
                #[inline]
                pub fn $func(&mut self) {
                    self.threnody.play_sound_effect(
                        stringify!($func),
                        (*$func()).clone(),
                        $stop_previous,
                    );
                }
            )*
        }

        pub fn load_sounds() {
            $( spawn(|| { $func(); }); )*
        }
    };
}

sounds!{
    THRENODY_SOUND = play_threnody(true) => {
        if IS_MOBILE {
            include_sound!("../../assets/test_mobile.mp3").unwrap()
        } else {
            include_sound!("../../assets/test_web.mp3").unwrap()
        }
    }
    VIDEO_SERIO_SOUND = play_video_serio(false) => include_sound!("../../assets/video_serio.mp3").unwrap()
    LA_ZUCCA_SOUND = play_la_zucca(false) => include_sound!("../../assets/la_zucca.mp3").unwrap()
}
