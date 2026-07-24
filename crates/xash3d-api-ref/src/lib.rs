#![doc = include_str!("../README.md")]
#![no_std]
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::type_complexity)]
#![cfg_attr(all(doc, docsrs), feature(doc_cfg))]

pub use xash3d_api::common;
pub use xash3d_api::player_move;
pub use xash3d_api::render;
pub use xash3d_api::studio;
pub use xash3d_api::tri;

pub mod fs {
    use crate::common::*;

    pub use libc::off_t;

    // TODO:
    pub type va_list = core::ffi::c_void;

    include!("generated/fs_api.rs");
}

use crate::common::*;
use crate::fs::*;
use crate::player_move::*;
use crate::render::*;
use crate::studio::*;
use crate::tri::*;

include!("generated/render.rs");
