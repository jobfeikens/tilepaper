// use std::error::Error;
mod cell;
mod invalid;
mod matrix;
mod tile;
mod tilegrid;
mod wfc;

use cell::Cell;
use grid::{Grid, grid};
use wfc::Wfc;

use rand::{SeedableRng, rngs::StdRng};
use std::error::Error;
use std::time::SystemTime;
use std::{io::Write};

use crate::render::test_mapper::TestMapper;
use crate::render::{render_grid};
use crate::{
    tilegrid::TilePaperGrid,
};
use crate::generate::level::tiles_from_level;
use crate::generate::tilesheet::tiles_from_tilesheet;
use crate::render::test_mapper2::TestMapper2;

mod render;
mod generate;
// use smithay_client_toolkit::{
//     compositor::{CompositorHandler, CompositorState},
//     delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_shm,
//     output::{OutputHandler, OutputState},
//     registry::{ProvidesRegistryState, RegistryState},
//     registry_handlers,
//     shell::{
//         WaylandSurface,
//         wlr_layer::{
//             Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
//             LayerSurfaceConfigure,
//         },
//     },
//     shm::{Shm, ShmHandler, slot::SlotPool},
// };
// use wayland_client::{
//     Connection, QueueHandle,
//     globals::registry_queue_init,
//     protocol::{wl_output, wl_shm, wl_surface},
// };
//
// delegate_compositor!(TilePaper);
// delegate_output!(TilePaper);
// delegate_shm!(TilePaper);
// delegate_layer!(TilePaper);
// delegate_registry!(TilePaper);
//
// struct TilePaper {
//     registry_state: RegistryState,
//     output_state: OutputState,
//     compositor_state: CompositorState,
//     shm_state: Shm,
//     layer_shell: LayerShell,
//     layer_surface: Option<LayerSurface>,
//     pool: Option<SlotPool>,
//     configured: bool,
//     width: u32,
//     height: u32,
// }
//
// impl CompositorHandler for TilePaper {
//     fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {}
//     fn scale_factor_changed(
//         &mut self,
//         _: &Connection,
//         _: &QueueHandle<Self>,
//         _: &wl_surface::WlSurface,
//         _: i32,
//     ) {
//     }
//     fn transform_changed(
//         &mut self,
//         _: &Connection,
//         _: &QueueHandle<Self>,
//         _: &wl_surface::WlSurface,
//         _: wl_output::Transform,
//     ) {
//     }
//     fn surface_enter(
//         &mut self,
//         _: &Connection,
//         _: &QueueHandle<Self>,
//         _: &wl_surface::WlSurface,
//         _: &wl_output::WlOutput,
//     ) {
//     }
//     fn surface_leave(
//         &mut self,
//         _: &Connection,
//         _: &QueueHandle<Self>,
//         _: &wl_surface::WlSurface,
//         _: &wl_output::WlOutput,
//     ) {
//     }
// }
//
// impl OutputHandler for TilePaper {
//     fn output_state(&mut self) -> &mut OutputState {
//         &mut self.output_state
//     }
//     fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
//     fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
//     fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
// }
//
// impl ShmHandler for TilePaper {
//     fn shm_state(&mut self) -> &mut Shm {
//         &mut self.shm_state
//     }
// }
//
// impl LayerShellHandler for TilePaper {
//     fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {}
//
//     fn configure(
//         &mut self,
//         _conn: &Connection,
//         qh: &QueueHandle<Self>,
//         layer: &LayerSurface,
//         configure: LayerSurfaceConfigure,
//         _serial: u32,
//     ) {
//         self.width = configure.new_size.0;
//         self.height = configure.new_size.1;
//
//         if !self.configured {
//             self.configured = true;
//             self.draw(qh, layer);
//         }
//     }
// }
//
// impl ProvidesRegistryState for TilePaper {
//     fn registry(&mut self) -> &mut RegistryState {
//         &mut self.registry_state
//     }
//     registry_handlers![OutputState];
// }
//
// impl TilePaper {
//     fn draw(&mut self, qh: &QueueHandle<Self>, layer: &LayerSurface) {
//         let width = self.width as i32;
//         let height = self.height as i32;
//         let stride = width * 4; // 4 bytes per pixel (ARGB8888)
//
//         // Create shared memory pool if needed
//         if self.pool.is_none() {
//             self.pool =
//                 Some(SlotPool::new((width * height * 4) as usize, &self.shm_state).unwrap());
//         }
//
//         let pool = self.pool.as_mut().unwrap();
//
//         // Get a buffer from the pool
//         let (buffer, canvas) = pool
//             .create_buffer(width, height, stride, wl_shm::Format::Argb8888)
//             .unwrap();
//
//         // Checkerboard pattern
//         for y in 0..height {
//             for x in 0..width {
//                 let pixel_idx = ((x + y * width) * 4) as usize;
//
//                 let square_size = 64;
//                 let is_light = ((x / square_size) + (y / square_size)) % 2 == 0;
//
//                 let color = if is_light { 200 } else { 50 };
//                 canvas[pixel_idx] = color; // B
//                 canvas[pixel_idx + 2] = color; // R
//                 canvas[pixel_idx + 1] = color; // G
//                 canvas[pixel_idx + 3] = 255; // A
//             }
//         }
//
//         let surface = layer.wl_surface();
//         let _ = buffer.attach_to(surface);
//         surface.damage_buffer(0, 0, width, height);
//         surface.commit();
//     }
// }

// fn main() -> Result<(), Box<dyn Error>> {
//     let conn = Connection::connect_to_env()?;
//     let (globals, mut event_queue) = registry_queue_init(&conn)?;
//     let qh = event_queue.handle();
//
//     let compositor_state = CompositorState::bind(&globals, &qh)?;
//     let layer_shell = LayerShell::bind(&globals, &qh)?;
//     let shm_state = Shm::bind(&globals, &qh)?;
//     let output_state = OutputState::new(&globals, &qh);
//
//     let surface = compositor_state.create_surface(&qh);
//
//     let layer_surface = layer_shell.create_layer_surface(
//         &qh,
//         surface,
//         Layer::Background,
//         Some("solid-color-background"),
//         None,
//     );
//
//     // Configure the layer surface
//     layer_surface.set_anchor(Anchor::all());
//     layer_surface.set_exclusive_zone(-1);
//     layer_surface.set_keyboard_interactivity(KeyboardInteractivity::None);
//     layer_surface.commit();
//
//     let mut tilepaper = TilePaper {
//         registry_state: RegistryState::new(&globals),
//         output_state,
//         compositor_state,
//         shm_state,
//         layer_shell,
//         layer_surface: Some(layer_surface),
//         pool: None,
//         configured: false,
//         width: 0,
//         height: 0,
//     };
//
//     loop {
//         event_queue.blocking_dispatch(&mut tilepaper)?;
//     }
// }

// 1440p
// const GRID_W: usize = 160;
// const GRID_H: usize = 90;

// debug
const DEBUG: bool = false;
const GRID_H: usize = 10;
const GRID_W: usize = 40;

pub fn main() -> Result<(), Box<dyn Error>> {
    // TODO:
    // Load in tilesheet

    // TODO:
    // Split tilesheet into tiles

    // TODO:
    // Encode tilesheet to some identifier
    //   - Identical tiles should be encoded as the same identifier
    let _tilesheet1: Grid<u8> = grid![
          [1, 2, 1, 1, 2, 2, 2, 2, 2, 2, 4, 1]
          [1, 1, 1, 1, 1, 4, 3, 1, 1, 4, 1, 1]
          [1, 1, 1, 1, 1, 4, 3, 1, 1, 1, 1, 1]
          [1, 3, 1, 1, 1, 1, 3, 3, 1, 1, 1, 1]
          [1, 3, 1, 1, 1, 1, 1, 3, 1, 1, 1, 1]
          [1, 3, 1, 4, 3, 1, 1, 3, 1, 1, 1, 4]
          [1, 1, 1, 4, 3, 1, 1, 3, 1, 4, 1, 4]
          [1, 1, 3, 4, 3, 1, 1, 3, 1, 4, 1, 1]
          [1, 1, 3, 4, 3, 2, 1, 1, 1, 1, 1, 1]
          [1, 1, 3, 4, 3, 2, 2, 1, 1, 1, 1, 1]
          [1, 1, 3, 4, 2, 2, 2, 1, 1, 1, 1, 1]
          [1, 1, 3, 1, 2, 2, 2, 2, 1, 1, 1, 1]
          [1, 1, 3, 1, 2, 2, 2, 2, 2, 1, 1, 3]
          [1, 1, 2, 2, 2, 2, 2, 2, 2, 1, 3, 3]];

    let _tilesheet2: Grid<u8> = grid![
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
          [1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 1]
          [1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1]
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]];

    let _tilesheet3: Grid<u8> = grid![
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]
          [2, 2, 2, 1, 1, 1]];

    let _tilesheet4: Grid<u8> = grid![
          [2, 2, 2, 2, 2, 2]
          [2, 2, 2, 2, 2, 2]
          [2, 2, 2, 2, 2, 2]
          [2, 2, 2, 2, 2, 2]
          [2, 2, 2, 2, 2, 2]
          [1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1]];

    let _tilesheet5: Grid<u8> = grid![
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1]
          [1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 2, 3, 3, 3, 3, 3, 2, 1]
          [1, 2, 3, 3, 3, 3, 3, 2, 1, 1, 2, 3, 3, 3, 3, 3, 2, 1]
          [1, 2, 3, 3, 3, 3, 3, 2, 1, 1, 2, 3, 3, 3, 3, 3, 2, 1]
          [1, 2, 3, 3, 3, 3, 3, 2, 1, 1, 2, 3, 3, 3, 3, 3, 2, 1]
          [1, 2, 3, 3, 3, 3, 3, 2, 1, 1, 2, 3, 3, 3, 3, 3, 2, 1]
          [1, 2, 3, 3, 3, 3, 3, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 1]
          [1, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]
          [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]];

    let _tilesheet6: Grid<u8> = grid![
          [1, 1, 1]
          [1, 2, 1]
          [1, 1, 1]
    ];

    let tilesheet = _tilesheet5;

    let start_entropy = (tilesheet.rows() + 1) * (tilesheet.cols() + 1);

    let tiles = tiles_from_level("levels/pokemon-emerald-route-103.png")?;
    // let tiles = tiles_from_tilesheet(&tilesheet);
    // TODO:
    // Calculate how many tiles in canvas
    // TODO:
    // Wave function collapse
    let rng = StdRng::seed_from_u64(rand::random());

    let start = SystemTime::now();

    let wfc =
        Wfc::init(GRID_H, GRID_W, Cell::new(start_entropy, tiles.clone()), rng);

    let tile_grid = wfc.generate();
    
    // let tile_grid = if DEBUG {
    //     // wfc.debug_generate()
    // } else {
    //     wfc.generate()
    // };
    
    let generate_done = SystemTime::now();
    let texture_mapper = TestMapper::load()?;
    let texture_mapper = TestMapper2 {};

    render_grid(tile_grid, &texture_mapper).save("out.png")?;
    println!(
        "Generate took {} ms, render took {} ms",
        generate_done.duration_since(start).unwrap().as_millis(),
        SystemTime::now()
            .duration_since(generate_done)
            .unwrap()
            .as_millis()
    );

    Ok(())
}
