//! Retired legacy implementation.
//!
//! The previous primitive multiplied the active render target, which also
//! contained BackdropLayer pixels. It is deliberately not compiled or used.
//! SheetAssemblyGroup opacity must be implemented by rendering that group to
//! an isolated, transparent, reusable GPU target and compositing it over the
//! fullscreen backdrop.
