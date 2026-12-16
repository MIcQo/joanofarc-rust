//! Platform boundary: window, GPU, audio device, clock.
//!
//! This is the only crate in the workspace permitted to contain unsafe code
//! and FFI bindings, behind a narrow platform abstraction.

