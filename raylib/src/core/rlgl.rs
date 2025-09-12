use raylib_sys::BlendMode;

use crate::{
    RaylibHandle, RaylibThread,
    drawing::{RaylibDraw, RaylibDrawHandle},
    math::Rectangle,
};

/// A unique wrapper mode that allows usage of rlgl functions for more advanced opengl trickery
pub struct RaylibGlMode<'a, T: 'a> {
    _encapsulated: &'a mut T,
    cleanup: Vec<Box<dyn Fn() -> ()>>,
}

pub trait RaylibGlModeExt
where
    Self: Sized,
{
    /// Activate rlgl mode through a handle
    #[inline]
    #[must_use]
    fn begin_gl_mode<'a, 'b>(&'a mut self, _: &RaylibThread) -> RaylibGlMode<'a, Self> {
        RaylibGlMode::new(self)
    }

    /// Use a closure to perform rlgl specific calls
    fn draw_gl_mode<'a>(&'a mut self, _: &RaylibThread, func: impl FnOnce(RaylibGlMode<'a, Self>)) {
        func(RaylibGlMode::new(self));
    }
}

// Only the DrawHandle and the RaylibHandle can start a texture
impl<'a> RaylibGlModeExt for RaylibDrawHandle<'a> {}
impl RaylibGlModeExt for RaylibHandle {}
impl<'a, 'b, T: 'a> RaylibDraw for RaylibGlMode<'a, T> {}

impl<'a, T: 'a> Drop for RaylibGlMode<'a, T> {
    fn drop(&mut self) {
        // Performs all the undo operations in reverse order. This can break things in some situations. It's expected users of this feature are intentional with their calls
        for callback in self.cleanup.iter().rev() {
            callback();
        }
    }
}

pub mod wrapper_types {
    // TODO add in any types that aren't already created by bind-gen or could be more usefully implemented
    #[repr(u32)]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum GlBlendEquation {
        Rgb = 32777,
        Alpha = 34877,
    }
}

/// This is the main implementation for wrappers
impl<'a, T: 'a> RaylibGlMode<'a, T> {
    // TODO: read through Khronos's docs to ensure I have accurate and useful docs on these functions

    pub fn set_rl_use_depth_test(&mut self, use_depth: bool) {
        unsafe {
            self.handle_callback_system(
                use_depth,
                crate::ffi::rlEnableDepthTest,
                crate::ffi::rlDisableDepthTest,
            );
        }
    }
    pub fn set_rl_use_depth_mask(&mut self, use_mask: bool) {
        unsafe {
            self.handle_callback_system(
                use_mask,
                crate::ffi::rlEnableDepthMask,
                crate::ffi::rlDisableDepthMask,
            );
        }
    }
    pub fn set_rl_use_backface_culling(&mut self, use_backface_culling: bool) {
        unsafe {
            self.handle_callback_system(
                use_backface_culling,
                crate::ffi::rlEnableBackfaceCulling,
                crate::ffi::rlDisableBackfaceCulling,
            );
        }
    }
    pub fn set_rl_use_scissor_test(&mut self, use_scissor: bool) {
        unsafe {
            self.handle_callback_system(
                use_scissor,
                crate::ffi::rlEnableScissorTest,
                crate::ffi::rlDisableScissorTest,
            );
        }
    }
    pub fn set_rl_scissor_test_region(x: i32, y: i32, width: i32, height: i32) {
        unsafe {
            crate::ffi::rlScissor(x, y, width, height);
        }
    }
    pub fn set_rl_scissor_test_region_rect(rect: Rectangle) {
        let x = rect.x as i32;
        let y = rect.y as i32;
        let width = rect.width as i32;
        let height = rect.height as i32;
        unsafe {
            crate::ffi::rlScissor(x, y, width, height);
        }
    }
    pub fn set_rl_use_point_mode(&mut self, use_point_mode: bool) {
        unsafe {
            self.handle_callback_system(
                use_point_mode,
                crate::ffi::rlEnablePointMode,
                crate::ffi::rlDisablePointMode,
            );
        }
    }

    pub fn set_rl_use_wire_mode(&mut self, use_wire_mode: bool) {
        unsafe {
            self.handle_callback_system(
                use_wire_mode,
                crate::ffi::rlEnableWireMode,
                crate::ffi::rlDisableWireMode,
            );
        }
    }

    pub fn set_rl_use_color_blend(&mut self, use_color_blend: bool) {
        unsafe {
            self.handle_callback_system(
                use_color_blend,
                crate::ffi::rlEnableColorBlend,
                crate::ffi::rlDisableColorBlend,
            );
        }
    }

    pub fn set_rl_line_width(&self, width: f32) {
        unsafe {
            crate::ffi::rlSetLineWidth(width);
        }
    }
    pub fn get_rl_line_width(&self) -> f32 {
        let width = unsafe { crate::ffi::rlGetLineWidth() };
        width
    }

    pub fn set_rl_use_smooth_lines(&mut self, use_smooth_lines: bool) {
        unsafe {
            self.handle_callback_system(
                use_smooth_lines,
                crate::ffi::rlEnableSmoothLines,
                crate::ffi::rlDisableSmoothLines,
            );
        }
    }

    pub fn set_rl_blend_mode(&self, blend: BlendMode) {
        unsafe {
            crate::ffi::rlSetBlendMode(blend as i32);
        }
    }

    pub fn set_rl_blend_mode_factors(
        &self,
        // FIXME: can these ints be wrapped in enums?
        source_factor: i32,
        dest_factor: i32,
        gl_equation: wrapper_types::GlBlendEquation,
    ) {
        unsafe {
            crate::ffi::rlSetBlendFactors(source_factor, dest_factor, gl_equation as i32);
        }
    }

    pub fn set_rl_blend_mode_factors_ex(
        &self,
        // FIXME: can these ints be wrapped in enums?
        source_rgb_factor: i32,
        dest_rgb_factor: i32,
        source_alpha_factor: i32,
        dest_alpha_factor: i32,
        equality_rgb: i32,
        equality_alpha: i32,
    ) {
        unsafe {
            crate::ffi::rlSetBlendFactorsSeparate(
                source_rgb_factor,
                dest_rgb_factor,
                source_alpha_factor,
                dest_alpha_factor,
                equality_rgb,
                equality_alpha,
            );
        }
    }
}

/// These are internal functionality functions
impl<'a, T: 'a> RaylibGlMode<'a, T> {
    pub(crate) fn new(cap: &'a mut T) -> Self {
        Self {
            _encapsulated: cap,
            cleanup: Vec::new(),
        }
    }

    unsafe fn handle_callback_system(
        &mut self,
        enable: bool,
        f_enable: unsafe extern "C" fn() -> (),
        f_disable: unsafe extern "C" fn() -> (),
    ) {
        // If I was extra smart, I'd set this up as a macro to make writing all these wrappers easier LOL
        let callbacks: (unsafe extern "C" fn() -> (), unsafe extern "C" fn() -> ()) = match enable {
            true => (f_enable, f_disable),
            false => (f_disable, f_enable),
        };
        unsafe {
            callbacks.0(); // call process func
        }
        self.cleanup.push(Box::new(move || unsafe {
            callbacks.1();
        }));
    }
}
