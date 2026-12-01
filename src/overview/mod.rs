use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use glam::Vec2;
use niri_config::{Config, OverviewConfig, OverviewStyle};
use smithay::backend::renderer::element::{Element, Id, RenderElement};
use smithay::backend::renderer::gles::{
    GlesError, GlesFrame, GlesRenderer, GlesTexProgram, Uniform,
};
use smithay::backend::renderer::utils::CommitCounter;
use smithay::backend::renderer::{Frame as _, Texture as _};
use smithay::desktop::layer_map::LayerMap;
use smithay::desktop::LayerSurface;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Size, Transform};
use smithay::wayland::compositor::{remove_pre_commit_hook, HookId};
use smithay::wayland::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerSurface as WlrLayerSurface};

use crate::animation::Clock;
use crate::render_helpers::background_effect::RenderParams;
use crate::render_helpers::effect_buffer::EffectBuffer;
use crate::render_helpers::framebuffer_effect::{FramebufferEffect, FramebufferEffectElement};
use crate::render_helpers::liquid_glass::LiquidGlassOptions;
use crate::render_helpers::renderer::{AsGlesFrame, NiriRenderer};
use crate::render_helpers::shaders::{mat3_uniform, Shaders};
use crate::render_helpers::xray::{Xray, XrayPos};
use crate::render_helpers::{RenderCtx, RenderTarget};
use crate::utils::region::TransformedRegion;
use crate::overview::grid::{GridCell, GridLayout};

/// State of the overview overlay
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverviewState {
    Closed,
    Opening,
    Open,
    Closing,
}

/// Overview overlay manager - handles the Mission Control-style grid
pub struct Overview {
    /// Layer surface for the overview overlay
    layer_surface: Option<LayerSurface>,

    /// Pre-commit hook for the layer surface
    pre_commit_hook: Option<HookId>,

    /// Current state
    state: OverviewState,

    /// Animation progress (0.0 to 1.0)
    animation_progress: f32,

    /// Animation start time
    animation_start: Option<Instant>,

    /// Target animation duration in milliseconds
    animation_duration_ms: f64,

    /// Configuration
    config: OverviewConfig,

    /// Grid layout
    grid_layout: Option<GridLayout>,

    /// Captured window thumbnails
    thumbnails: Vec<WindowThumbnail>,

    /// Xray for background sampling
    xray: Xray,

    /// Framebuffer effect for capturing window contents
    framebuffer_effect: FramebufferEffect,

    /// Clock for animations
    clock: Clock,

    /// Output size
    output_size: Size<f64, Logical>,

    /// Scale factor
    scale: f64,
}

/// A captured window thumbnail
#[derive(Debug)]
struct WindowThumbnail {
    window_id: u32,
    element: FramebufferEffectElement,
    geometry: Rectangle<f64, Logical>,
    workspace_index: usize,
    title: String,
    app_id: String,
}

impl Overview {
    pub fn new(config: &Config, output_size: Size<f64, Logical>, scale: f64, clock: Clock) -> Self {
        let mut overview_config = OverviewConfig::default();
        overview_config.merge_with(&config.overview.lniri_overview);

        Self {
            layer_surface: None,
            pre_commit_hook: None,
            state: OverviewState::Closed,
            animation_progress: 0.0,
            animation_start: None,
            animation_duration_ms: overview_config.animation_duration,
            config: overview_config,
            grid_layout: None,
            thumbnails: Vec::new(),
            xray: Xray::new(),
            framebuffer_effect: FramebufferEffect::new(),
            clock,
            output_size,
            scale,
        }
    }

    /// Update configuration
    pub fn update_config(&mut self, config: &Config) {
        let mut overview_config = OverviewConfig::default();
        overview_config.merge_with(&config.overview.lniri_overview);
        self.config = overview_config;
        self.animation_duration_ms = overview_config.animation_duration;
    }

    /// Update output size
    pub fn update_sizes(&mut self, output_size: Size<f64, Logical>, scale: f64) {
        self.output_size = output_size;
        self.scale = scale;
    }

    /// Open the overview with the given windows
    pub fn open(
        &mut self,
        windows: Vec<(u32, Rectangle<f64, Logical>, usize, String, String)>,
    ) {
        if self.state == OverviewState::Open || self.state == OverviewState::Opening {
            return;
        }

        // Calculate grid layout
        let grid_gap = self.config.grid_gap;
        let max_thumbnail_size = Some(Size::new(400.0, 300.0));

        self.grid_layout = Some(if self.config.show_workspace_labels {
            GridLayout::calculate_by_workspace(windows.clone(), self.output_size, grid_gap, max_thumbnail_size)
        } else {
            GridLayout::calculate(windows.clone(), self.output_size, grid_gap, max_thumbnail_size)
        });

        // Create layer surface for the overlay
        self.create_layer_surface();

        // Capture thumbnails for each window
        self.capture_thumbnails(windows);

        // Start opening animation
        self.state = OverviewState::Opening;
        self.animation_start = Some(Instant::now());
        self.animation_progress = 0.0;
    }

    /// Close the overview
    pub fn close(&mut self) {
        if self.state == OverviewState::Closed || self.state == OverviewState::Closing {
            return;
        }

        self.state = OverviewState::Closing;
        self.animation_start = Some(Instant::now());
        self.animation_progress = 1.0;
    }

    /// Toggle overview
    pub fn toggle(
        &mut self,
        windows: Vec<(u32, Rectangle<f64, Logical>, usize, String, String)>,
    ) {
        match self.state {
            OverviewState::Closed => self.open(windows),
            OverviewState::Open | OverviewState::Opening => self.close(),
            OverviewState::Closing => {
                // If currently closing, restart opening
                self.open(windows);
            }
        }
    }

    /// Check if overview is active (open or animating)
    pub fn is_active(&self) -> bool {
        self.state != OverviewState::Closed
    }

    /// Check if animations are ongoing
    pub fn are_animations_ongoing(&self) -> bool {
        self.state == OverviewState::Opening || self.state == OverviewState::Closing
    }

    /// Create the layer-shell surface for the overview overlay
    fn create_layer_surface(&mut self) {
        // This will be called from the compositor's layer shell integration
        // For now, we'll use a placeholder - actual implementation needs compositor integration
    }

    /// Capture thumbnails for all windows
    fn capture_thumbnails(&mut self, windows: Vec<(u32, Rectangle<f64, Logical>, usize, String, String)>) {
        self.thumbnails.clear();

        for (window_id, geometry, workspace_index, title, app_id) in windows {
            let element = self.framebuffer_effect.render(
                None,
                RenderParams {
                    geometry,
                    scale: self.scale,
                    clip: None,
                    subregion: None,
                },
                None, // blur options
                0.02, // noise
                1.0,  // saturation
                Some(self.config.glass.into()),
                0.0,  // padding
            );

            self.thumbnails.push(WindowThumbnail {
                window_id,
                element,
                geometry,
                workspace_index,
                title,
                app_id,
            });
        }
    }

    /// Update animation progress
    pub fn tick(&mut self) {
        if let Some(start) = self.animation_start {
            let elapsed = start.elapsed().as_millis() as f64;
            let progress = (elapsed / self.animation_duration_ms).min(1.0) as f32;

            match self.state {
                OverviewState::Opening => {
                    self.animation_progress = progress;
                    if progress >= 1.0 {
                        self.state = OverviewState::Open;
                        self.animation_progress = 1.0;
                        self.animation_start = None;
                    }
                }
                OverviewState::Closing => {
                    self.animation_progress = 1.0 - progress;
                    if progress >= 1.0 {
                        self.state = OverviewState::Closed;
                        self.animation_progress = 0.0;
                        self.animation_start = None;
                        self.thumbnails.clear();
                        self.grid_layout = None;
                    }
                }
                _ => {}
            }
        }
    }

    /// Render the overview overlay
    pub fn render<R: NiriRenderer>(
        &self,
        mut ctx: RenderCtx<R>,
        push: &mut dyn FnMut(crate::niri_render_elements::LayerSurfaceRenderElement<R>),
    ) {
        if self.state == OverviewState::Closed || self.thumbnails.is_empty() {
            return;
        }

        let Some(grid_layout) = &self.grid_layout else {
            return;
        };

        let alpha = self.animation_progress;

        // Render background dim
        self.render_background(ctx.renderer, alpha, push);

        // Render each thumbnail with glass effect
        for thumbnail in &self.thumbnails {
            if let Some(cell) = grid_layout.cells.iter().find(|c| c.window_id == thumbnail.window_id) {
                self.render_thumbnail(ctx.as_gles(), cell, thumbnail, alpha, push);
            }
        }

        // Render workspace labels if enabled
        if self.config.show_workspace_labels {
            self.render_workspace_labels(ctx.as_gles(), grid_layout, alpha, push);
        }
    }

    fn render_background<R: NiriRenderer>(
        &self,
        renderer: &mut R,
        alpha: f32,
        push: &mut dyn FnMut(crate::niri_render_elements::LayerSurfaceRenderElement<R>),
    ) {
        // Render a semi-transparent dark background
        use crate::render_helpers::solid_color::{SolidColorBuffer, SolidColorRenderElement};

        let mut buffer = SolidColorBuffer::new(
            (0.0, 0.0),
            [0.0, 0.0, 0.0, 0.7 * alpha as f32],
        );
        buffer.resize(self.output_size.to_physical_precise_round(Scale::from(self.scale)).to_logical(self.scale));

        let elem = SolidColorRenderElement::from_buffer(
            &buffer,
            Point::new(0.0, 0.0),
            alpha,
            smithay::backend::renderer::element::Kind::Unspecified,
        );

        push(elem.into());
    }

    fn render_thumbnail<R: NiriRenderer + AsGlesFrame>(
        &self,
        mut ctx: RenderCtx<R>,
        cell: &GridCell,
        thumbnail: &WindowThumbnail,
        alpha: f32,
        push: &mut dyn FnMut(crate::niri_render_elements::LayerSurfaceRenderElement<R>),
    ) {
        let scale = Scale::from(self.scale);

        // Apply glass effect using the existing framebuffer effect pipeline
        let geometry = cell.geometry;

        // Create a render element for the thumbnail with glass effect
        let mut element = thumbnail.element.clone();
        element.geometry = geometry;

        // Scale the element for animation
        let anim_scale = 0.8 + 0.2 * alpha; // Zoom in from 80% to 100%
        let center = geometry.loc + geometry.size.to_point() * 0.5;
        let scaled_size = geometry.size * anim_scale as f64;
        let scaled_geo = Rectangle::new(center - scaled_size.to_point() * 0.5, scaled_size);

        element.geometry = scaled_geo;

        // Apply alpha
        // Note: FramebufferEffectElement doesn't have alpha directly, we use the shader uniform
        push(element.into());
    }

    fn render_workspace_labels<R: NiriRenderer + AsGlesFrame>(
        &self,
        _ctx: RenderCtx<R>,
        _grid_layout: &GridLayout,
        _alpha: f32,
        _push: &mut dyn FnMut(crate::niri_render_elements::LayerSurfaceRenderElement<R>),
    ) {
        // TODO: Implement workspace label rendering
        // This would require text rendering which is more complex
    }

    /// Handle input events (mouse click, key press)
    pub fn handle_input(&mut self, _event: &crate::input::InputEvent) -> bool {
        // TODO: Handle input for window selection
        false
    }

    /// Get the window ID under a given point (for click handling)
    pub fn window_at_point(&self, point: Point<f64, Logical>) -> Option<u32> {
        let Some(grid_layout) = &self.grid_layout else {
            return None;
        };

        for cell in &grid_layout.cells {
            if cell.geometry.contains(point) {
                return Some(cell.window_id);
            }
        }

        None
    }
}

impl Drop for Overview {
    fn drop(&mut self) {
        if let (Some(surface), Some(hook)) = (self.layer_surface.take(), self.pre_commit_hook.take()) {
            remove_pre_commit_hook(surface.wl_surface(), &hook);
        }
    }
}

/// Convert LiquidGlass config to LiquidGlassOptions for rendering
impl From<niri_config::LiquidGlass> for LiquidGlassOptions {
    fn from(config: niri_config::LiquidGlass) -> Self {
        let mode = match config.mode {
            niri_config::LiquidGlassMode::Liquid => 0.0,
            niri_config::LiquidGlassMode::KwinGlass => 1.0,
        };

        Self {
            liquidity: config.liquidity as f32,
            refraction_strength: config.refraction_strength as f32,
            power_factor: config.power_factor as f32,
            refraction_a: config.refraction_a as f32,
            refraction_b: config.refraction_b as f32,
            refraction_c: config.refraction_c as f32,
            refraction_d: config.refraction_d as f32,
            refraction_power: config.refraction_power as f32,
            glow_weight: config.glow_weight as f32,
            glow_bias: config.glow_bias as f32,
            glow_edge0: config.glow_edge0 as f32,
            glow_edge1: config.glow_edge1 as f32,
            edge_lighting: config.edge_lighting as f32,
            fringing: config.fringing as f32,
            refraction_dilute: config.refraction_dilute as f32,
            dilute_strength: config.dilute_strength as f32,
            dilute_fringing: config.dilute_fringing as f32,
            physical_refraction: config.physical_refraction as f32,
            lens_distortion: config.lens_distortion as f32,
            brightness: config.brightness as f32,
            contrast: config.contrast as f32,
            saturation: config.saturation as f32,
            vibrancy: config.vibrancy as f32,
            adaptive_dim: config.adaptive_dim as f32,
            adaptive_boost: config.adaptive_boost as f32,
            edge_thickness: config.edge_thickness as f32,
            edge_padding: config.edge_padding as f32,
            refraction_bevel_intensity: config.refraction_bevel_intensity as f32,
            refraction_offset_strength: config.refraction_offset_strength as f32,
            oklab_saturation: config.oklab_saturation as f32,
            mode: mode as u32,
        }
    }
}