use dropify_lib::desktop::ClosePolicy;
use dropify_lib::types::CloseAction;

#[test]
fn closing_while_playing_with_keep_playing_hides() {
    assert_eq!(ClosePolicy::decide(true, true), CloseAction::Hide);
}

#[test]
fn closing_while_playing_without_keep_playing_quits() {
    assert_eq!(ClosePolicy::decide(true, false), CloseAction::Quit);
}

#[test]
fn closing_while_paused_quits_either_way() {
    assert_eq!(ClosePolicy::decide(false, true), CloseAction::Quit);
    assert_eq!(ClosePolicy::decide(false, false), CloseAction::Quit);
}
