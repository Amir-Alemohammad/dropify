use super::InhibitHandle;

/// What `SuspendInhibitor` knows: the player, whether it wants suspend held off, and the
/// inhibition it holds.
#[derive(Debug, Default)]
pub struct InhibitState {
    pub playing: bool,
    /// Playing with the setting on, and not shut down: the last decision taken.
    pub wanted: bool,
    /// Set on quit: nothing is inhibited after that.
    pub closed: bool,
    pub handle: Option<InhibitHandle>,
}
