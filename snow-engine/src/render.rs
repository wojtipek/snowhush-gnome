use std::collections::HashMap;
use std::ffi::{CString, c_void};
use std::mem::size_of;

use snowhush_core::grain;
use snowhush_core::geometry::V2;
use snowhush_core::halloween::{self, PUMPKIN_ASPECT, PUMPKIN_CANDLE, SIGN_CAPTIONS};
use snowhush_core::simulation::{BOUGH_SEGMENTS, COLUMN_WIDTH, PileLayer, PumpkinSprite, SnowSimulation, Sprite, TREE_HEIGHT, TreePiece, spark_pieces};

use crate::damage::PileShape;
use crate::gl::{self, Gl, GLint, GLuint};
use crate::png;

mod picture;

pub use picture::{Lying, Painting};

const HEIGHTS_WIDTH: i32 = 4096;
const MAX_OCCLUDERS: usize = 16;
const MAX_MASKS: usize = 32;
pub const LANTERN_REACH: f32 = 130.0;

const SPRITE_VERTEX: &str = include_str!("shaders/sprite.vert");
const SPRITE_FRAGMENT: &str = include_str!("shaders/sprite.frag");
const PILE_VERTEX: &str = include_str!("shaders/pile.vert");
const PILE_FRAGMENT: &str = include_str!("shaders/pile.frag");
const SIGN_VERTEX: &str = include_str!("shaders/sign.vert");
const SIGN_FRAGMENT: &str = include_str!("shaders/sign.frag");
const PUMPKIN_VERTEX: &str = include_str!("shaders/pumpkin.vert");
const PUMPKIN_FRAGMENT: &str = include_str!("shaders/pumpkin.frag");
const FIELD_FRAGMENT: &str = include_str!("shaders/field.frag");
const GLASS_VERTEX: &str = include_str!("shaders/glass.vert");
const GLASS_FRAGMENT: &str = include_str!("shaders/glass.frag");
const DROP: &str = include_str!("shaders/drop.glsl");
const LEAVES: &str = include_str!("shaders/leaves.glsl");
const LITTER: &str = include_str!("shaders/litter.glsl");
const TREE: &str = include_str!("shaders/tree.glsl");
const CRUMBS: &str = include_str!("shaders/crumbs.glsl");
const BOUGH_VERTEX: &str = include_str!("shaders/bough.vert");
const BOUGH_FRAGMENT: &str = include_str!("shaders/bough.frag");
const DECOR_VERTEX: &str = include_str!("shaders/decor.vert");
const DECOR_FRAGMENT: &str = include_str!("shaders/decor.frag");
const SPARK_VERTEX: &str = include_str!("shaders/spark.vert");
const SPARK_FRAGMENT: &str = include_str!("shaders/spark.frag");
const NEEDLES: [&[u8]; 3] =
    [include_bytes!("../assets/tree/needles-0.png"), include_bytes!("../assets/tree/needles-1.png"), include_bytes!("../assets/tree/needles-2.png")];
const TREE_UNIFORMS: [&str; 11] = ["viewSize", "shake", "time", "light", "shadowTint", "bulbCount", "bulbs", "panel", "needles", "masks", "maskCount"];
const AIR_UNIT: u32 = 5;
const SNOW_UNIT: u32 = 6;
const FADE_VERTEX: &str = "#version 300 es
void main() {
    gl_Position = vec4(float(gl_VertexID & 1) * 2.0 - 1.0, float(gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0);
}
";
const FADE_FRAGMENT: &str = "#version 300 es
precision mediump float;
out vec4 color;
void main() {
    color = vec4(0.0);
}
";

fn included(source: &str) -> String {
    source
        .replace("#include \"drop.glsl\"", DROP)
        .replace("#include \"leaves.glsl\"", LEAVES)
        .replace("#include \"litter.glsl\"", LITTER)
        .replace("#include \"tree.glsl\"", TREE)
        .replace("#include \"crumbs.glsl\"", CRUMBS)
}

const SIGNS: [&[u8]; SIGN_CAPTIONS.len()] = [
    include_bytes!("../assets/signs/sign-00.png"),
    include_bytes!("../assets/signs/sign-01.png"),
    include_bytes!("../assets/signs/sign-02.png"),
    include_bytes!("../assets/signs/sign-03.png"),
    include_bytes!("../assets/signs/sign-04.png"),
    include_bytes!("../assets/signs/sign-05.png"),
    include_bytes!("../assets/signs/sign-06.png"),
    include_bytes!("../assets/signs/sign-07.png"),
    include_bytes!("../assets/signs/sign-08.png"),
    include_bytes!("../assets/signs/sign-09.png"),
    include_bytes!("../assets/signs/sign-10.png"),
    include_bytes!("../assets/signs/sign-11.png"),
];
const PUMPKIN: [&[u8]; 2] = [include_bytes!("../assets/lanterns/shell.png"), include_bytes!("../assets/lanterns/face.png")];

#[cfg(test)]
pub const PICTURES_FOR_TESTS: [(&str, &[u8]); 14] = [
    ("sign-00", SIGNS[0]),
    ("sign-01", SIGNS[1]),
    ("sign-02", SIGNS[2]),
    ("sign-03", SIGNS[3]),
    ("sign-04", SIGNS[4]),
    ("sign-05", SIGNS[5]),
    ("sign-06", SIGNS[6]),
    ("sign-07", SIGNS[7]),
    ("sign-08", SIGNS[8]),
    ("sign-09", SIGNS[9]),
    ("sign-10", SIGNS[10]),
    ("sign-11", SIGNS[11]),
    ("shell", PUMPKIN[0]),
    ("face", PUMPKIN[1]),
];

#[derive(Clone, Copy)]
pub struct Ambient {
    pub light: [f32; 3],
    pub shadow_tint: [f32; 4],
    pub night: f32,
    pub lantern: V2,
}

struct Program {
    id: GLuint,
    uniforms: HashMap<&'static str, GLint>,
}

impl Program {
    fn at(&self, name: &str) -> GLint {
        self.uniforms.get(name).copied().unwrap_or(-1)
    }
}

pub struct Frame {
    pub sprites: usize,
    pub piles: Vec<PileShape>,
    pub extras: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Whole { without: Option<[f32; 3]> },
    Only { edge: [f32; 3], area: [f32; 4] },
}

impl Scene {
    fn shows(&self, pile: &PileLayer) -> bool {
        let on = |[left, right, top]: [f32; 3]| {
            (pile.origin.y - top).abs() < 6.0 && pile.origin.x < right && pile.origin.x + pile.count as f32 * COLUMN_WIDTH > left
        };
        match *self {
            Scene::Whole { without } => !without.is_some_and(on),
            Scene::Only { edge, .. } => on(edge),
        }
    }

    fn view(&self, size: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        match *self {
            Scene::Whole { .. } => ([0.0, 0.0], size),
            Scene::Only { area, .. } => ([area[0], area[1]], [area[2], area[3]]),
        }
    }
}

pub struct Renderer {
    pub gl: Gl,
    snow_texture: u32,
    sprite: Program,
    pile: Program,
    sign: Program,
    pumpkin: Program,
    field: Program,
    glass: Program,
    fade: Program,
    fields_drawable: bool,
    fields: HashMap<(i32, i32), (GLuint, GLuint, std::time::Instant)>,
    sprite_vao: GLuint,
    empty_vao: GLuint,
    sprite_buffer: GLuint,
    sprite_capacity: usize,
    heights_texture: GLuint,
    heights_rows: i32,
    sprites: Vec<Sprite>,
    heights: Vec<f32>,
    signs: Vec<Option<(GLuint, [f32; 2])>>,
    pumpkin_pictures: [Option<GLuint>; 2],
    bough: Program,
    decor: Program,
    spark: Program,
    tree_vao: GLuint,
    tree_buffer: GLuint,
    needles: Option<GLuint>,
    airs: HashMap<usize, (GLuint, u64)>,
    picture_programs: Option<picture::Programs>,
}

impl Renderer {
    pub fn new(gl: Gl) -> Result<Renderer, String> {
        unsafe {
            let renderer = cstr((gl.GetString)(gl::RENDERER));
            let version = cstr((gl.GetString)(gl::VERSION));
            crate::log!("GPU: {renderer} ({version})");

            let sprite = program(
                &gl,
                SPRITE_VERTEX,
                &included(SPRITE_FRAGMENT),
                &["viewSize", "scale", "time", "light", "shadowTint", "rim", "lantern", "pumpkins", "shake", "panel", "masks", "maskCount", "autumn", "blossom", "wilt", "glass", "field", "air", "snow"],
            )?;
            let field =
                program(&gl, SPRITE_VERTEX, &included(FIELD_FRAGMENT), &["viewSize", "scale", "time", "lantern", "pumpkins", "shake", "panel", "field", "glass", "air"])?;
            let glass = program(&gl, GLASS_VERTEX, GLASS_FRAGMENT, &["field", "light", "scale"])?;
            let fade = program(&gl, FADE_VERTEX, FADE_FRAGMENT, &[])?;
            let extensions = cstr((gl.GetString)(gl::EXTENSIONS));
            let fields_drawable = extensions.contains("GL_EXT_color_buffer_float") || extensions.contains("GL_EXT_color_buffer_half_float");
            let pile = program(
                &gl,
                PILE_VERTEX,
                &included(PILE_FRAGMENT),
                &[
                    "viewSize",
                    "scale",
                    "time",
                    "columnWidth",
                    "columnCount",
                    "pileTop",
                    "occluderCount",
                    "origin",
                    "pileBottom",
                    "viewOrigin",
                    "viewExtent",
                    "heightOffset",
                    "light",
                    "shadowTint",
                    "rim",
                    "lantern",
                    "pumpkins",
                    "shake",
                    "occluders",
                    "heights",
                    "panel",
                    "masks",
                    "maskCount",
                    "autumn",
                    "blossom",
                    "wilt",
                    "drift",
                    "behindGlass",
                    "snow",
                ],
            )?;
            let sign = program(
                &gl,
                SIGN_VERTEX,
                SIGN_FRAGMENT,
                &["viewSize", "shake", "anchor", "size", "angle", "time", "ground", "light", "lantern", "pumpkins", "panel", "picture", "masks", "maskCount"],
            )?;
            let pumpkin = program(
                &gl,
                PUMPKIN_VERTEX,
                PUMPKIN_FRAGMENT,
                &["viewSize", "shake", "anchor", "size", "wick", "seed", "time", "light", "night", "panel", "shell", "face", "masks", "maskCount"],
            )?;

            let mut vaos = [0; 2];
            (gl.GenVertexArrays)(2, vaos.as_mut_ptr());
            let mut buffer = 0;
            (gl.GenBuffers)(1, &mut buffer);
            let mut texture = 0;
            (gl.GenTextures)(1, &mut texture);

            (gl.BindVertexArray)(vaos[0]);
            (gl.BindBuffer)(gl::ARRAY_BUFFER, buffer);
            let stride = size_of::<Sprite>() as i32;
            let attributes: [(u32, i32, usize); 16] = [
                (0, 2, 0),
                (1, 2, 8),
                (2, 1, 16),
                (3, 1, 20),
                (4, 1, 24),
                (5, 1, 28),
                (6, 3, 32),
                (7, 1, 44),
                (8, 4, 48),
                (9, 4, 64),
                (10, 2, 80),
                (11, 3, 88),
                (12, 2, 100),
                (13, 2, 108),
                (14, 4, 116),
                (15, 3, 132),
            ];
            for (location, size, offset) in attributes {
                (gl.EnableVertexAttribArray)(location);
                (gl.VertexAttribPointer)(location, size, gl::FLOAT, 0, stride, offset as *const c_void);
                (gl.VertexAttribDivisor)(location, 1);
            }
            (gl.BindVertexArray)(0);

            let bough = program(&gl, BOUGH_VERTEX, &included(BOUGH_FRAGMENT), &TREE_UNIFORMS)?;
            let decor = program(&gl, DECOR_VERTEX, &included(DECOR_FRAGMENT), &TREE_UNIFORMS)?;
            let spark = program(&gl, SPARK_VERTEX, SPARK_FRAGMENT, &["viewSize", "shake", "covers", "coverCount", "panel"])?;
            let mut tree_vao = 0;
            (gl.GenVertexArrays)(1, &mut tree_vao);
            let mut tree_buffer = 0;
            (gl.GenBuffers)(1, &mut tree_buffer);
            (gl.BindVertexArray)(tree_vao);
            (gl.BindBuffer)(gl::ARRAY_BUFFER, tree_buffer);
            for location in 0..6u32 {
                (gl.EnableVertexAttribArray)(location);
                (gl.VertexAttribPointer)(location, 4, gl::FLOAT, 0, size_of::<TreePiece>() as i32, (location as usize * 16) as *const c_void);
                (gl.VertexAttribDivisor)(location, 1);
            }
            (gl.BindVertexArray)(0);

            (gl.BindTexture)(gl::TEXTURE_2D, texture);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE);

            check(&gl, "przygotowanie")?;
            let snow_texture = snow_grain(&gl);
            Ok(Renderer {
                gl,
                snow_texture,
                sprite,
                pile,
                sign,
                pumpkin,
                bough,
                decor,
                spark,
                tree_vao,
                tree_buffer,
                needles: None,
                airs: HashMap::new(),
                picture_programs: None,
                field,
                glass,
                fade,
                fields_drawable,
                fields: HashMap::new(),
                sprite_vao: vaos[0],
                empty_vao: vaos[1],
                sprite_buffer: buffer,
                sprite_capacity: 0,
                heights_texture: texture,
                heights_rows: 0,
                sprites: Vec::new(),
                heights: Vec::new(),
                signs: vec![None; SIGNS.len()],
                pumpkin_pictures: [None; 2],
            })
        }
    }

    pub fn draw(
        &mut self,
        simulation: &SnowSimulation,
        size: (i32, i32),
        scale: f32,
        ambient: Ambient,
        time: f32,
        masks: &[[f32; 4]],
        opacity: f32,
        scene: Scene,
    ) -> Result<Frame, String> {
        let masks = &masks[..masks.len().min(MAX_MASKS)];
        let only = matches!(scene, Scene::Only { .. });
        let sprite_count = if only { 0 } else { simulation.sprite_count() };
        if self.sprites.len() < sprite_count {
            self.sprites.resize(sprite_count.max(1024) * 3 / 2, Sprite::default());
        }
        let sprites = if only { 0 } else { simulation.write_sprites(&mut self.sprites) };
        let columns = simulation.column_count().max(256);
        if self.heights.len() < columns {
            self.heights.resize(columns, 0.0);
        }
        let piles = simulation.write_layers(&mut self.heights);
        let shapes: Vec<PileShape> = piles
            .iter()
            .map(|pile| PileShape {
                origin: (pile.origin.x, pile.origin.y),
                count: pile.count,
                bottom: pile.bottom,
                top: pile.top,
                heights: self.heights[pile.offset..pile.offset + 2 * pile.count].to_vec(),
            })
            .collect();
        let piles: Vec<PileLayer> = piles.into_iter().filter(|pile| scene.shows(pile)).collect();
        let signs = if only { Vec::new() } else { simulation.signs() };
        for sign in &signs {
            self.load_sign(sign.caption);
        }
        let pumpkins = if only { Vec::new() } else { simulation.pumpkins() };
        if !pumpkins.is_empty() {
            self.load_pumpkin();
        }
        let ghosts = self.sprites[..sprites].iter().any(|sprite| sprite.ghost[0] > 0.0);
        let tree = simulation.tree().filter(|tree| !only && tree.base.y > -TREE_HEIGHT - 30.0);
        if tree.is_some() {
            self.load_needles();
        }
        let lights = simulation.tree_lights();
        let garland: Vec<f32> = lights.iter().flat_map(|(light, _)| *light).collect();
        let garland_colors: Vec<f32> = lights.iter().flat_map(|(_, color)| [color[0], color[1], color[2], 0.0]).collect();
        let fireworks = simulation.fireworks().filter(|_| !only);
        let extras = ambient.night > 0.0 || ghosts || !signs.is_empty() || !pumpkins.is_empty() || tree.is_some() || fireworks.is_some();
        if sprites > 0 {
            self.bind_air(simulation);
        }

        let view = [simulation.width(), simulation.height()];
        let (light, shadow_tint) = halloween::moonlit(ambient.light, ambient.shadow_tint, ambient.night);
        let light = [light[0], light[1], light[2], 1.0];
        let rim = [1.0, 0.56, 0.2, 0.3 * ambient.night];
        let lantern = [ambient.lantern.x, ambient.lantern.y, LANTERN_REACH, ambient.night];
        let mut candles = [[0.0f32; 4]; 3];
        for (candle, pumpkin) in candles.iter_mut().zip(&pumpkins) {
            let wick = wick(pumpkin);
            *candle = [wick.x, wick.y, pumpkin.width * 1.6, 0.4 + 0.6 * ambient.night];
        }
        let shake = simulation.shake();
        let shake = [shake.x, shake.y];
        let panel = [0.0f32; 4];
        let autumn = if simulation.leafy() { 1.0 } else { 0.0 };
        let blossom = if simulation.blossom() { 1.0 } else { 0.0 };
        let wilt = if simulation.wilts() { 1.0 } else { 0.0 };

        let glass = sprites > 0 && self.fields_drawable && simulation.has_glass_drops();
        self.prepare_field(glass, size);
        let gl = &self.gl;
        unsafe {
            (gl.Viewport)(0, 0, size.0, size.1);
            (gl.ClearColor)(0.0, 0.0, 0.0, 0.0);
            (gl.Clear)(gl::COLOR_BUFFER_BIT);
            (gl.Enable)(gl::BLEND);
            (gl.BlendFunc)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);

            let common = |p: &Program| {
                (gl.Uniform2f)(p.at("viewSize"), view[0], view[1]);
                (gl.Uniform2f)(p.at("shake"), shake[0], shake[1]);
                (gl.Uniform1f)(p.at("time"), time);
                (gl.Uniform4f)(p.at("light"), light[0], light[1], light[2], light[3]);
                (gl.Uniform4fv)(p.at("panel"), 1, panel.as_ptr());
                (gl.Uniform4fv)(p.at("lantern"), 1, lantern.as_ptr());
                (gl.Uniform4fv)(p.at("pumpkins"), 3, candles.as_ptr().cast());
                (gl.Uniform4fv)(p.at("rim"), 1, rim.as_ptr());
                (gl.Uniform4fv)(p.at("shadowTint"), 1, shadow_tint.as_ptr());
                (gl.Uniform1f)(p.at("scale"), scale);
                (gl.Uniform1f)(p.at("autumn"), autumn);
                (gl.Uniform1f)(p.at("blossom"), blossom);
                (gl.Uniform1f)(p.at("wilt"), wilt);
            };
            let set_masks = |p: &Program, on: bool| {
                let count = if on { masks.len() } else { 0 };
                (gl.Uniform1i)(p.at("maskCount"), count as i32);
                if count > 0 {
                    (gl.Uniform4fv)(p.at("masks"), count as i32, masks.as_ptr().cast());
                }
            };

            let draw_sparks = |pieces: &[TreePiece], covers: &[f32]| {
                if pieces.is_empty() {
                    return;
                }
                let p = &self.spark;
                (gl.UseProgram)(p.id);
                (gl.BindVertexArray)(self.tree_vao);
                (gl.BindBuffer)(gl::ARRAY_BUFFER, self.tree_buffer);
                (gl.BufferData)(gl::ARRAY_BUFFER, size_of_val(pieces) as isize, pieces.as_ptr().cast(), gl::STREAM_DRAW);
                (gl.Uniform2f)(p.at("viewSize"), view[0], view[1]);
                (gl.Uniform2f)(p.at("shake"), shake[0], shake[1]);
                (gl.Uniform4fv)(p.at("panel"), 1, panel.as_ptr());
                (gl.Uniform1i)(p.at("coverCount"), (covers.len() / 4) as i32);
                if !covers.is_empty() {
                    (gl.Uniform4fv)(p.at("covers"), (covers.len() / 4) as i32, covers.as_ptr());
                }
                (gl.DrawArraysInstanced)(gl::TRIANGLE_STRIP, 0, 4, pieces.len() as i32);
            };
            if let Some(fireworks) = fireworks {
                let covers: Vec<f32> = if masks.is_empty() {
                    simulation.covers.iter().take(32).flatten().copied().collect()
                } else {
                    masks.iter().flatten().copied().collect()
                };
                draw_sparks(&spark_pieces(&fireworks.sparks, time), &covers);
            }
            if let Some(tree) = tree
                && let Some(needles) = self.needles
            {
                let drawing = tree.drawing();
                let bulbs: Vec<f32> = drawing.bulbs.iter().flat_map(|bulb| bulb.place.into_iter().chain(bulb.color)).collect();
                if tree.floor > 0.0 {
                    let bottom = (tree.floor * size.1 as f32 / view[1].max(1.0)).round() as i32;
                    (gl.Enable)(gl::SCISSOR_TEST);
                    (gl.Scissor)(0, bottom, size.0, size.1 - bottom);
                }
                (gl.ActiveTexture)(gl::TEXTURE0);
                (gl.BindTexture)(gl::TEXTURE_2D_ARRAY, needles);
                (gl.BindVertexArray)(self.tree_vao);
                (gl.BindBuffer)(gl::ARRAY_BUFFER, self.tree_buffer);
                for (p, pieces, vertices) in [
                    (&self.decor, &drawing.back, 4),
                    (&self.bough, &drawing.boughs, (BOUGH_SEGMENTS as i32 + 1) * 2),
                    (&self.decor, &drawing.decor, 4),
                ] {
                    if pieces.is_empty() {
                        continue;
                    }
                    (gl.UseProgram)(p.id);
                    (gl.Uniform2f)(p.at("viewSize"), view[0], view[1]);
                    (gl.Uniform2f)(p.at("shake"), shake[0], shake[1]);
                    (gl.Uniform1f)(p.at("time"), time);
                    (gl.Uniform4f)(p.at("light"), light[0], light[1], light[2], light[3]);
                    (gl.Uniform4fv)(p.at("shadowTint"), 1, shadow_tint.as_ptr());
                    (gl.Uniform4fv)(p.at("panel"), 1, panel.as_ptr());
                    let count = drawing.bulbs.len().min(46);
                    (gl.Uniform1i)(p.at("bulbCount"), count as i32);
                    if count > 0 {
                        (gl.Uniform4fv)(p.at("bulbs"), (count * 2) as i32, bulbs.as_ptr());
                    }
                    (gl.Uniform1i)(p.at("needles"), 0);
                    set_masks(p, true);
                    (gl.BufferData)(gl::ARRAY_BUFFER, size_of_val(pieces.as_slice()) as isize, pieces.as_ptr().cast(), gl::STREAM_DRAW);
                    (gl.DrawArraysInstanced)(gl::TRIANGLE_STRIP, 0, vertices, pieces.len() as i32);
                }
                (gl.BindTexture)(gl::TEXTURE_2D_ARRAY, 0);
                (gl.Disable)(gl::SCISSOR_TEST);
            }
            if let Some(fireworks) = fireworks {
                draw_sparks(&spark_pieces(&fireworks.held, time), &[]);
            }

            if !pumpkins.is_empty()
                && let [Some(shell), Some(face)] = self.pumpkin_pictures
            {
                let p = &self.pumpkin;
                (gl.UseProgram)(p.id);
                (gl.BindVertexArray)(self.empty_vao);
                (gl.ActiveTexture)(gl::TEXTURE1);
                (gl.BindTexture)(gl::TEXTURE_2D, face);
                (gl.ActiveTexture)(gl::TEXTURE0);
                (gl.BindTexture)(gl::TEXTURE_2D, shell);
                common(p);
                set_masks(p, true);
                (gl.Uniform1f)(p.at("night"), ambient.night);
                (gl.Uniform1i)(p.at("shell"), 0);
                (gl.Uniform1i)(p.at("face"), 1);
                for sitting in &pumpkins {
                    let wick = wick(sitting);
                    (gl.Uniform2f)(p.at("anchor"), sitting.anchor.x, sitting.anchor.y);
                    (gl.Uniform2f)(p.at("size"), sitting.width, sitting.width * PUMPKIN_ASPECT);
                    (gl.Uniform2f)(p.at("wick"), wick.x, wick.y);
                    (gl.Uniform1f)(p.at("seed"), sitting.seed);
                    (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, 4);
                }
            }

            if !piles.is_empty() {
                let rows = (self.heights.len() as i32 + HEIGHTS_WIDTH - 1) / HEIGHTS_WIDTH;
                let padded = (rows * HEIGHTS_WIDTH) as usize;
                if self.heights.len() < padded {
                    self.heights.resize(padded, 0.0);
                }
                (gl.ActiveTexture)(gl::TEXTURE0);
                (gl.BindTexture)(gl::TEXTURE_2D, self.heights_texture);
                (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
                if rows != self.heights_rows {
                    (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::R32F, HEIGHTS_WIDTH, rows, 0, gl::RED, gl::FLOAT, self.heights.as_ptr().cast());
                    self.heights_rows = rows;
                } else {
                    (gl.TexSubImage2D)(gl::TEXTURE_2D, 0, 0, 0, HEIGHTS_WIDTH, rows, gl::RED, gl::FLOAT, self.heights.as_ptr().cast());
                }
                (gl.ActiveTexture)(gl::TEXTURE0 + SNOW_UNIT);
                (gl.BindTexture)(gl::TEXTURE_2D, self.snow_texture);
                (gl.ActiveTexture)(gl::TEXTURE0);
                let p = &self.pile;
                (gl.UseProgram)(p.id);
                (gl.BindVertexArray)(self.empty_vao);
                common(p);
                (gl.Uniform1i)(p.at("heights"), 0);
                (gl.Uniform1i)(p.at("snow"), SNOW_UNIT as i32);
                (gl.Uniform1f)(p.at("columnWidth"), COLUMN_WIDTH);
                let (view_origin, view_extent) = scene.view(view);
                (gl.Uniform2f)(p.at("viewOrigin"), view_origin[0], view_origin[1]);
                (gl.Uniform2f)(p.at("viewExtent"), view_extent[0], view_extent[1]);
                (gl.Uniform4fv)(p.at("garland"), 3, garland.as_ptr());
                (gl.Uniform4fv)(p.at("garlandColors"), 3, garland_colors.as_ptr());
                for pile in &piles {
                    let occluders = pile.occluders.len().min(MAX_OCCLUDERS);
                    (gl.Uniform1i)(p.at("columnCount"), pile.count as i32);
                    (gl.Uniform1f)(p.at("pileTop"), pile.top + grain::REACH);
                    (gl.Uniform1f)(p.at("pileBottom"), pile.bottom);
                    (gl.Uniform2f)(p.at("origin"), pile.origin.x, pile.origin.y);
                    (gl.Uniform1f)(p.at("drift"), pile.drift);
                    (gl.Uniform1f)(p.at("behindGlass"), if pile.behind_glass { 1.0 } else { 0.0 });
                    (gl.Uniform1i)(p.at("heightOffset"), pile.offset as i32);
                    (gl.Uniform1i)(p.at("occluderCount"), occluders as i32);
                    if occluders > 0 {
                        (gl.Uniform4fv)(p.at("occluders"), occluders as i32, pile.occluders.as_ptr().cast());
                    }
                    set_masks(p, pile.origin.y.abs() < 0.5);
                    (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, 4);
                }
            }

            if !signs.is_empty() {
                let p = &self.sign;
                (gl.UseProgram)(p.id);
                (gl.BindVertexArray)(self.empty_vao);
                (gl.ActiveTexture)(gl::TEXTURE0);
                common(p);
                set_masks(p, true);
                (gl.Uniform1i)(p.at("picture"), 0);
                for held in &signs {
                    let Some(&Some((texture, sign_size))) = self.signs.get(held.caption) else { continue };
                    (gl.BindTexture)(gl::TEXTURE_2D, texture);
                    (gl.Uniform2f)(p.at("anchor"), held.anchor.x, held.anchor.y);
                    (gl.Uniform2f)(p.at("size"), sign_size[0], sign_size[1]);
                    (gl.Uniform1f)(p.at("angle"), held.angle);
                    (gl.Uniform1f)(p.at("ground"), held.ground);
                    (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, 4);
                }
            }

            if sprites > 0 {
                (gl.BindBuffer)(gl::ARRAY_BUFFER, self.sprite_buffer);
                let bytes = (sprites * size_of::<Sprite>()) as isize;
                if sprites > self.sprite_capacity {
                    self.sprite_capacity = self.sprites.len();
                    (gl.BufferData)(gl::ARRAY_BUFFER, (self.sprite_capacity * size_of::<Sprite>()) as isize, std::ptr::null(), gl::DYNAMIC_DRAW);
                }
                (gl.BufferSubData)(gl::ARRAY_BUFFER, 0, bytes, self.sprites.as_ptr().cast());
                (gl.BindVertexArray)(self.sprite_vao);
                let field = if glass { self.fields.get(&size).map(|&(texture, framebuffer, _)| (texture, framebuffer)) } else { None };
                let drops = if field.is_some() { drop_bounds(&self.sprites[..sprites], shake, view, size) } else { [0.0; 4] };
                if let Some((_, framebuffer)) = field {
                    let p = &self.field;
                    (gl.BindFramebuffer)(gl::FRAMEBUFFER, framebuffer);
                    (gl.Enable)(gl::SCISSOR_TEST);
                    scissor(gl, drops, 8.0, size);
                    (gl.Clear)(gl::COLOR_BUFFER_BIT);
                    (gl.BlendFunc)(gl::ONE, gl::ONE);
                    (gl.UseProgram)(p.id);
                    common(p);
                    (gl.Uniform1f)(p.at("field"), 1.0);
                    (gl.Uniform1f)(p.at("glass"), 1.0);
                    (gl.Uniform1i)(p.at("air"), AIR_UNIT as i32);
                    (gl.DrawArraysInstanced)(gl::TRIANGLE_STRIP, 0, 4, sprites as i32);
                    (gl.Disable)(gl::SCISSOR_TEST);
                    (gl.BindFramebuffer)(gl::FRAMEBUFFER, 0);
                    (gl.BlendFunc)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                }
                let p = &self.sprite;
                (gl.UseProgram)(p.id);
                common(p);
                set_masks(p, true);
                (gl.Uniform1f)(p.at("glass"), if field.is_some() { 1.0 } else { 0.0 });
                (gl.Uniform1f)(p.at("field"), 0.0);
                (gl.Uniform1i)(p.at("air"), AIR_UNIT as i32);
                (gl.Uniform1i)(p.at("snow"), SNOW_UNIT as i32);
                (gl.DrawArraysInstanced)(gl::TRIANGLE_STRIP, 0, 4, sprites as i32);
                if let Some((texture, _)) = field {
                    let p = &self.glass;
                    (gl.BindVertexArray)(self.empty_vao);
                    (gl.UseProgram)(p.id);
                    (gl.ActiveTexture)(gl::TEXTURE0);
                    (gl.BindTexture)(gl::TEXTURE_2D, texture);
                    (gl.Uniform1i)(p.at("field"), 0);
                    (gl.Uniform4f)(p.at("light"), light[0], light[1], light[2], light[3]);
                    (gl.Uniform1f)(p.at("scale"), scale);
                    (gl.Enable)(gl::SCISSOR_TEST);
                    scissor(gl, drops, 4.0, size);
                    (gl.DrawArrays)(gl::TRIANGLES, 0, 3);
                    (gl.Disable)(gl::SCISSOR_TEST);
                }
            }
            if opacity < 1.0 {
                (gl.BindVertexArray)(self.empty_vao);
                (gl.UseProgram)(self.fade.id);
                (gl.BlendColor)(0.0, 0.0, 0.0, opacity);
                (gl.BlendFuncSeparate)(gl::ZERO, gl::CONSTANT_ALPHA, gl::ZERO, gl::CONSTANT_ALPHA);
                (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, 4);
                (gl.BlendFunc)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            }
            (gl.BindVertexArray)(0);
            check(gl, "rysowanie")?;
        }
        Ok(Frame { sprites, piles: shapes, extras })
    }

    pub fn clear_surface(&self, size: (i32, i32)) {
        let gl = &self.gl;
        unsafe {
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, 0);
            (gl.Viewport)(0, 0, size.0, size.1);
            (gl.ClearColor)(0.0, 0.0, 0.0, 0.0);
            (gl.Clear)(gl::COLOR_BUFFER_BIT);
        }
    }

    fn bind_air(&mut self, simulation: &SnowSimulation) {
        let (cells, size, version) = simulation.picture_air();
        let key = simulation as *const SnowSimulation as usize;
        let gl = &self.gl;
        unsafe {
            (gl.ActiveTexture)(gl::TEXTURE0 + AIR_UNIT);
            let texture = match self.airs.get(&key) {
                Some(&(texture, seen)) if seen == version => texture,
                held => {
                    let texture = match held {
                        Some(&(texture, _)) => texture,
                        None => {
                            let mut texture = 0;
                            (gl.GenTextures)(1, &mut texture);
                            texture
                        }
                    };
                    (gl.BindTexture)(gl::TEXTURE_2D, texture);
                    (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 1);
                    let blank = [255u8, 255, 255, 0];
                    let (pixels, width, height) = if size.0 > 0 { (cells, size.0, size.1) } else { (&blank[..], 1, 1) };
                    (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::RGBA8 as GLint, width as i32, height as i32, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels.as_ptr().cast());
                    (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR);
                    (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR);
                    (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE);
                    (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE);
                    (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
                    self.airs.insert(key, (texture, version));
                    texture
                }
            };
            (gl.BindTexture)(gl::TEXTURE_2D, texture);
            (gl.ActiveTexture)(gl::TEXTURE0);
        }
    }

    pub fn forget_air(&mut self, simulation: &SnowSimulation) {
        let key = simulation as *const SnowSimulation as usize;
        if let Some((texture, _)) = self.airs.remove(&key) {
            unsafe { (self.gl.DeleteTextures)(1, &texture) };
        }
    }

    fn load_needles(&mut self) {
        if self.needles.is_some() {
            return;
        }
        let mut pixels = Vec::new();
        let mut size = (0, 0);
        for data in NEEDLES {
            let Ok(picture) = png::decode(data) else { return };
            size = (picture.width, picture.height);
            let mut layer = picture.pixels;
            for pixel in layer.chunks_exact_mut(4) {
                let alpha = pixel[3] as u32;
                for channel in &mut pixel[..3] {
                    *channel = ((*channel as u32 * alpha + 127) / 255) as u8;
                }
            }
            pixels.extend(layer);
        }
        let gl = &self.gl;
        let mut texture = 0;
        unsafe {
            (gl.GenTextures)(1, &mut texture);
            (gl.ActiveTexture)(gl::TEXTURE0);
            (gl.BindTexture)(gl::TEXTURE_2D_ARRAY, texture);
            (gl.TexParameteri)(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR);
            (gl.TexParameteri)(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_MAG_FILTER, gl::LINEAR);
            (gl.TexParameteri)(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE);
            (gl.TexParameteri)(gl::TEXTURE_2D_ARRAY, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE);
            (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
            (gl.TexImage3D)(
                gl::TEXTURE_2D_ARRAY,
                0,
                gl::RGBA8 as GLint,
                size.0 as i32,
                size.1 as i32,
                NEEDLES.len() as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                pixels.as_ptr().cast(),
            );
            (gl.GenerateMipmap)(gl::TEXTURE_2D_ARRAY);
            (gl.BindTexture)(gl::TEXTURE_2D_ARRAY, 0);
        }
        self.needles = Some(texture);
    }

    fn prepare_field(&mut self, glass: bool, size: (i32, i32)) {
        let gl = &self.gl;
        unsafe {
            let now = std::time::Instant::now();
            let gone: Vec<(i32, i32)> = self
                .fields
                .iter()
                .filter(|&(&made, &(_, _, used))| !glass || (made != size && now.duration_since(used).as_secs_f32() > 2.0))
                .map(|(&made, _)| made)
                .collect();
            for key in gone {
                if let Some((texture, framebuffer, _)) = self.fields.remove(&key) {
                    (gl.DeleteFramebuffers)(1, &framebuffer);
                    (gl.DeleteTextures)(1, &texture);
                }
            }
            if !glass {
                return;
            }
            if let Some(field) = self.fields.get_mut(&size) {
                field.2 = now;
                return;
            }
            let mut texture = 0;
            (gl.GenTextures)(1, &mut texture);
            (gl.BindTexture)(gl::TEXTURE_2D, texture);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE);
            (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::RG16F, size.0.max(1), size.1.max(1), 0, gl::RG, gl::HALF_FLOAT, std::ptr::null());
            let mut framebuffer = 0;
            (gl.GenFramebuffers)(1, &mut framebuffer);
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.FramebufferTexture2D)(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, texture, 0);
            let complete = (gl.CheckFramebufferStatus)(gl::FRAMEBUFFER) == gl::FRAMEBUFFER_COMPLETE;
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, 0);
            if complete {
                self.fields.insert(size, (texture, framebuffer, now));
            } else {
                (gl.DeleteFramebuffers)(1, &framebuffer);
                (gl.DeleteTextures)(1, &texture);
                self.fields_drawable = false;
            }
        }
    }

    pub fn sprites(&self, count: usize) -> &[Sprite] {
        &self.sprites[..count.min(self.sprites.len())]
    }

    pub fn clear(&self, size: (i32, i32)) {
        unsafe {
            (self.gl.Viewport)(0, 0, size.0, size.1);
            (self.gl.ClearColor)(0.0, 0.0, 0.0, 0.0);
            (self.gl.Clear)(gl::COLOR_BUFFER_BIT);
        }
    }

    fn load_sign(&mut self, caption: usize) {
        if self.signs.get(caption).is_none_or(Option::is_some) {
            return;
        }
        if let Some((texture, [width, height])) = self.picture(SIGNS[caption], false) {
            self.signs[caption] = Some((texture, [width as f32 / 2.0, height as f32 / 2.0]));
        }
    }

    fn load_pumpkin(&mut self) {
        for (part, data) in PUMPKIN.iter().enumerate() {
            if self.pumpkin_pictures[part].is_none() {
                self.pumpkin_pictures[part] = self.picture(data, true).map(|(texture, _)| texture);
            }
        }
    }

    fn picture(&self, data: &[u8], mipmapped: bool) -> Option<(GLuint, [u32; 2])> {
        let mut picture = match png::decode(data) {
            Ok(picture) => picture,
            Err(error) => {
                crate::log!("obrazek Halloween: {error}");
                return None;
            }
        };
        for pixel in picture.pixels.chunks_exact_mut(4) {
            let alpha = pixel[3] as u32;
            for channel in &mut pixel[..3] {
                *channel = ((*channel as u32 * alpha + 127) / 255) as u8;
            }
        }
        let gl = &self.gl;
        unsafe {
            let mut texture = 0;
            (gl.GenTextures)(1, &mut texture);
            (gl.ActiveTexture)(gl::TEXTURE0);
            (gl.BindTexture)(gl::TEXTURE_2D, texture);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, if mipmapped { gl::LINEAR_MIPMAP_LINEAR } else { gl::LINEAR });
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP_TO_EDGE);
            (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE);
            (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
            (gl.TexImage2D)(
                gl::TEXTURE_2D,
                0,
                gl::RGBA8 as GLint,
                picture.width as i32,
                picture.height as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                picture.pixels.as_ptr().cast(),
            );
            if mipmapped {
                (gl.GenerateMipmap)(gl::TEXTURE_2D);
            }
            Some((texture, [picture.width, picture.height]))
        }
    }
}

fn wick(pumpkin: &PumpkinSprite) -> V2 {
    let [across, up] = PUMPKIN_CANDLE;
    pumpkin.anchor + V2::new((across - 0.5) * pumpkin.width, up * pumpkin.width * PUMPKIN_ASPECT)
}

fn drop_bounds(sprites: &[Sprite], shake: [f32; 2], view: [f32; 2], size: (i32, i32)) -> [f32; 4] {
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for sprite in sprites.iter().filter(|sprite| sprite.rain[0] > 1.5 && sprite.rain[0] < 2.5) {
        let speed = sprite.velocity.length();
        let reach = sprite.size.max(1.5) * 1.1 + (speed * 0.08).min(sprite.size * 0.9) + speed * 0.024 + 1.0;
        let (x, y) = (sprite.position.x + shake[0], sprite.position.y + shake[1]);
        bounds = [bounds[0].min(x - reach), bounds[1].min(y - reach), bounds[2].max(x + reach), bounds[3].max(y + reach)];
    }
    let (across, up) = (size.0 as f32 / view[0], size.1 as f32 / view[1]);
    [bounds[0] * across, bounds[1] * up, bounds[2] * across, bounds[3] * up]
}

unsafe fn scissor(gl: &Gl, bounds: [f32; 4], margin: f32, size: (i32, i32)) {
    let (width, height) = (size.0 as f32, size.1 as f32);
    let left = (bounds[0] - margin).floor().clamp(0.0, width) as i32;
    let bottom = (bounds[1] - margin).floor().clamp(0.0, height) as i32;
    let right = (bounds[2] + margin).ceil().clamp(0.0, width) as i32;
    let top = (bounds[3] + margin).ceil().clamp(0.0, height) as i32;
    unsafe { (gl.Scissor)(left, bottom, (right - left).max(0), (top - bottom).max(0)) };
}

fn check(gl: &Gl, what: &str) -> Result<(), String> {
    let error = unsafe { (gl.GetError)() };
    if error == gl::NO_ERROR { Ok(()) } else { Err(format!("OpenGL: błąd 0x{error:x} ({what})")) }
}

fn cstr(pointer: *const u8) -> String {
    if pointer.is_null() { String::new() } else { unsafe { std::ffi::CStr::from_ptr(pointer.cast()) }.to_string_lossy().into_owned() }
}

unsafe fn shader(gl: &Gl, kind: u32, source: &str) -> Result<GLuint, String> {
    unsafe {
        let id = (gl.CreateShader)(kind);
        let c = CString::new(source).unwrap();
        let pointer = c.as_ptr();
        (gl.ShaderSource)(id, 1, &pointer, std::ptr::null());
        (gl.CompileShader)(id);
        let mut ok = 0;
        (gl.GetShaderiv)(id, gl::COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let mut length = 0;
            (gl.GetShaderiv)(id, gl::INFO_LOG_LENGTH, &mut length);
            let mut log = vec![0u8; length.max(1) as usize];
            (gl.GetShaderInfoLog)(id, length, std::ptr::null_mut(), log.as_mut_ptr().cast());
            return Err(format!("shader nie kompiluje się: {}", String::from_utf8_lossy(&log)));
        }
        Ok(id)
    }
}

unsafe fn program(gl: &Gl, vertex: &str, fragment: &str, names: &[&'static str]) -> Result<Program, String> {
    unsafe {
        let v = shader(gl, gl::VERTEX_SHADER, vertex)?;
        let f = shader(gl, gl::FRAGMENT_SHADER, fragment)?;
        let id = (gl.CreateProgram)();
        (gl.AttachShader)(id, v);
        (gl.AttachShader)(id, f);
        (gl.LinkProgram)(id);
        let mut ok = 0;
        (gl.GetProgramiv)(id, gl::LINK_STATUS, &mut ok);
        if ok == 0 {
            let mut length = 0;
            (gl.GetProgramiv)(id, gl::INFO_LOG_LENGTH, &mut length);
            let mut log = vec![0u8; length.max(1) as usize];
            (gl.GetProgramInfoLog)(id, length, std::ptr::null_mut(), log.as_mut_ptr().cast());
            return Err(format!("program nie łączy się: {}", String::from_utf8_lossy(&log)));
        }
        (gl.DeleteShader)(v);
        (gl.DeleteShader)(f);
        let uniforms = names
            .iter()
            .map(|&name| {
                let c = CString::new(name).unwrap();
                (name, (gl.GetUniformLocation)(id, c.as_ptr()))
            })
            .collect();
        Ok(Program { id, uniforms })
    }
}

fn snow_grain(gl: &Gl) -> u32 {
    let (pixels, width, height) = match png::decode(grain::PICTURE) {
        Ok(picture) => grain::halved(&picture.pixels, picture.width as usize, picture.height as usize),
        Err(_) => (grain::AVERAGE.to_vec(), 1, 1),
    };
    let mut texture = 0;
    unsafe {
        (gl.GenTextures)(1, &mut texture);
        (gl.ActiveTexture)(gl::TEXTURE0 + SNOW_UNIT);
        (gl.BindTexture)(gl::TEXTURE_2D, texture);
        for (parameter, value) in [
            (gl::TEXTURE_MIN_FILTER, gl::LINEAR),
            (gl::TEXTURE_MAG_FILTER, gl::LINEAR),
            (gl::TEXTURE_WRAP_S, gl::REPEAT),
            (gl::TEXTURE_WRAP_T, gl::REPEAT),
        ] {
            (gl.TexParameteri)(gl::TEXTURE_2D, parameter, value as i32);
        }
        (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
        (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::RGBA8 as i32, width as i32, height as i32, 0, gl::RGBA, gl::UNSIGNED_BYTE, pixels.as_ptr().cast());
        (gl.ActiveTexture)(gl::TEXTURE0);
    }
    texture
}
