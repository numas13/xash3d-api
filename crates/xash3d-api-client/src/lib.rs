#![doc = include_str!("../README.md")]
#![no_std]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::type_complexity)]
#![cfg_attr(all(doc, docsrs), feature(doc_cfg))]

pub use xash3d_api::common;
pub use xash3d_api::keys;
pub use xash3d_api::net;
pub use xash3d_api::player_move;
pub use xash3d_api::render;
pub use xash3d_api::studio;
pub use xash3d_api::tri;

pub mod event {
    use crate::common::*;
    use crate::player_move::*;

    include!("generated/event_api.rs");
}

pub mod efx {
    use crate::common::*;

    include!("generated/efx_api.rs");
}

#[allow(clippy::missing_safety_doc)]
pub mod sound {
    use crate::common::*;

    include!("generated/sound_api.rs");
}

use core::{ffi::c_int, mem};

use crate::common::*;
use crate::efx::*;
use crate::event::*;
use crate::net::*;
use crate::player_move::*;
use crate::render::*;
use crate::sound::*;
use crate::studio::*;
use crate::tri::*;

include!("generated/client.rs");

impl Default for SCREENINFO {
    fn default() -> SCREENINFO {
        Self {
            iSize: mem::size_of::<Self>() as c_int,
            ..unsafe { mem::zeroed() }
        }
    }
}
