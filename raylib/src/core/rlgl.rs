use crate::{
    RaylibHandle, RaylibThread,
    drawing::{RaylibDraw, RaylibDrawHandle},
};

/// A unique wrapper mode that allows usage of rlgl functions for more advanced opengl trickery
pub struct RaylibGlMode<'a, T: 'a>(&'a mut T);

pub trait RaylibGlModeExt
where
    Self: Sized,
{
    /// Activate rlgl mode through a handle
    #[inline]
    #[must_use]
    fn begin_gl_mode<'a, 'b>(&'a mut self, _: &RaylibThread) -> RaylibGlMode<'a, Self> {
        RaylibGlMode(self)
    }

    /// Use a closure to perform rlgl specific calls
    fn draw_gl_mode<'a>(&'a mut self, _: &RaylibThread, func: impl FnOnce(RaylibGlMode<'a, Self>)) {
        func(RaylibGlMode(self));
    }
}

// Only the DrawHandle and the RaylibHandle can start a texture
impl<'a> RaylibGlModeExt for RaylibDrawHandle<'a> {}
impl RaylibGlModeExt for RaylibHandle {}
impl<'a, 'b, T: 'a> RaylibDraw for RaylibGlMode<'a, T> {}

impl<'a, T: 'a> RaylibGlMode<'a, T> {
    pub fn set_depth(use_depth: bool) {
        unsafe {
            match use_depth {
                true => crate::ffi::rlEnableDepthTest(),
                false => crate::ffi::rlDisableDepthTest(),
            }
        }
    }
}
