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

use crate::common::*;
use crate::net::*;

include!("generated/menu.rs");
