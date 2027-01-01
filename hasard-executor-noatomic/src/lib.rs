#![no_std]

//! Experimental placeholder for a no-atomic executor backend.
//!
//! Intentionally empty: do not use in production. The BK7238 bring-up showed
//! that spawn/poll can work, but timer wake integration needs a complete
//! no-atomic design (state/run queue/timer queue/wake path) validated on HW.
