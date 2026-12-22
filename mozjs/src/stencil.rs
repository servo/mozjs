/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this file,
 * You can obtain one at http://mozilla.org/MPL/2.0/. */

use std::mem::MaybeUninit;
use std::ptr;
use std::slice;

use crate::context::JSContext;
use crate::glue::{DecodeStencil_C, EncodeStencil_C, FreeTranscodeBuffer_C};
use crate::rust::Stencil;
use mozjs_sys::jsapi::JS;

pub fn encode_stencil(cx: &mut JSContext, stencil: &mut JS::Stencil) -> Result<Vec<u8>, ()> {
    let mozjs_buffer = ptr::null_mut();
    let mut length = 0;

    unsafe {
        let result = EncodeStencil_C(cx.ptr.as_ptr(), stencil, mozjs_buffer, &raw mut length);

        if result != JS::TranscodeResult::Ok {
            return Err(());
        }
    }

    let vec = unsafe { slice::from_raw_parts(*mozjs_buffer, length as usize) }.to_vec();

    unsafe {
        FreeTranscodeBuffer_C(mozjs_buffer, &raw mut length as usize);
    }
    Ok(vec)
}

pub fn decode_stencil(cx: &JSContext, mut buffer: Vec<u8>) -> Result<Stencil, ()> {
    let mut stencil = MaybeUninit::uninit();
    let result = unsafe {
        DecodeStencil_C(
            cx.ptr.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len().try_into().unwrap(),
            stencil.as_mut_ptr(),
        )
    };
    if result != JS::TranscodeResult::Ok {
        return Err(());
    }

    Ok(unsafe { Stencil::from_raw(stencil.assume_init()) })
}
