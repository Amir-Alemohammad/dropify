use std::os::fd::OwnedFd;

/// Proof that suspend is inhibited; giving it back lets the computer suspend again.
#[derive(Debug)]
pub enum InhibitHandle {
    /// GNOME session manager: the cookie `Uninhibit` takes.
    Cookie(u32),
    /// logind: the inhibition lasts while this descriptor is open.
    Fd(OwnedFd),
}
