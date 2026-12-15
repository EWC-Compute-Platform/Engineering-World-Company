//! Three small components on the path from designing a spacecraft to delegating to it.
//!
//! * [`design`]  searches a component catalogue for the lightest design that closes.
//! * [`command`] builds and accepts telecommand frames, and checks addressing before flight.
//! * [`monitor`] lets an untrusted advisor propose actions inside a verified safety envelope.
//!
//! Educational model. See `docs/limitations.md` before using any number.

pub mod command;
pub mod design;
pub mod monitor;
pub mod rng;
