use dropify_lib::desktop::HideState;

#[test]
fn a_fresh_state_is_not_hidden_and_lets_the_app_exit() {
    let state = HideState::new();
    assert!(!state.is_hidden());
    assert!(!state.prevents_exit(None));
}

#[test]
fn the_last_window_closing_while_hidden_on_purpose_does_not_exit() {
    let state = HideState::new();
    state.hide();
    assert!(state.is_hidden());
    assert!(state.prevents_exit(None));
}

#[test]
fn an_explicit_exit_is_never_prevented() {
    let state = HideState::new();
    state.hide();
    assert!(!state.prevents_exit(Some(0)));
}

#[test]
fn showing_the_window_again_clears_hidden_on_purpose() {
    let state = HideState::new();
    state.hide();
    state.clear();
    assert!(!state.is_hidden());
    assert!(!state.prevents_exit(None));
}
