//! The media keys of a keyboard, which control whatever is playing on the computer, so they need
//! nothing from the connected device

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKey {
    PlayPause,
    Next,
    Previous,
}

impl MediaKey {
    /// The same gestures as the buttons on most headsets
    pub fn for_presses(presses: u32) -> Self {
        match presses {
            1 => Self::PlayPause,
            2 => Self::Next,
            _ => Self::Previous,
        }
    }
}

/// The error is the id of a message telling the user what is missing
#[derive(Debug, Clone, Copy)]
pub enum MediaError {
    #[cfg(target_os = "macos")]
    NotAllowed,
    #[cfg(not(any(target_os = "macos", windows)))]
    NoPlayerctl,
}

#[cfg(target_os = "macos")]
pub fn press(key: MediaKey) -> Result<(), MediaError> {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
    use objc2_core_graphics::{
        CGEvent, CGEventTapLocation, CGPreflightPostEventAccess, CGRequestPostEventAccess,
    };
    use objc2_foundation::NSPoint;

    // macOS drops the events of apps that are not allowed to post them
    if !CGPreflightPostEventAccess() {
        CGRequestPostEventAccess();
        return Err(MediaError::NotAllowed);
    }
    // from IOKit's ev_keymap.h
    let code: isize = match key {
        MediaKey::PlayPause => 16,
        MediaKey::Next => 17,
        MediaKey::Previous => 18,
    };
    for state in [0xA_isize, 0xB] {
        // media keys have no virtual key code, they are system defined events of subtype 8
        let event = NSEvent::otherEventWithType_location_modifierFlags_timestamp_windowNumber_context_subtype_data1_data2(
            NSEventType::SystemDefined,
            NSPoint::new(0.0, 0.0),
            NSEventModifierFlags((state << 8) as usize),
            0.0,
            0,
            None,
            8,
            (code << 16) | (state << 8),
            -1,
        );
        if let Some(event) = event.and_then(|event| event.CGEvent()) {
            CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&event));
        }
    }
    Ok(())
}

#[cfg(windows)]
pub fn press(key: MediaKey) -> Result<(), MediaError> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
        VK_MEDIA_PREV_TRACK, keybd_event,
    };

    let code = match key {
        MediaKey::PlayPause => VK_MEDIA_PLAY_PAUSE,
        MediaKey::Next => VK_MEDIA_NEXT_TRACK,
        MediaKey::Previous => VK_MEDIA_PREV_TRACK,
    };
    for flags in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] {
        // SAFETY: takes only plain values
        unsafe { keybd_event(code.0 as u8, 0, flags, 0) };
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn press(key: MediaKey) -> Result<(), MediaError> {
    let command = match key {
        MediaKey::PlayPause => "play-pause",
        MediaKey::Next => "next",
        MediaKey::Previous => "previous",
    };
    std::process::Command::new("playerctl")
        .arg(command)
        .spawn()
        .map(|mut child| {
            std::thread::spawn(move || child.wait());
        })
        .map_err(|_| MediaError::NoPlayerctl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_presses_skip() {
        assert_eq!(MediaKey::for_presses(1), MediaKey::PlayPause);
        assert_eq!(MediaKey::for_presses(2), MediaKey::Next);
        assert_eq!(MediaKey::for_presses(3), MediaKey::Previous);
        assert_eq!(MediaKey::for_presses(4), MediaKey::Previous);
    }
}
