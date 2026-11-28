use std::collections::HashMap;

use snowhush_core::snowman::writing::{Image, Shown, Typesetter};
use snowhush_core::snowman::{Drawing, Picture};
use snowhush_core::wallpaper::drawing::{self, Cap};
use snowhush_core::wallpaper::{GROUND, Scene};

use super::{Program, Renderer, program};
use crate::gl::{self, GLint, GLuint};

const COVER_VERTEX: &str = include_str!("../shaders/cover.vert");
const LIE_FRAGMENT: &str = include_str!("../shaders/lie.frag");
const SHOW_FRAGMENT: &str = include_str!("../shaders/show.frag");
const CAP_VERTEX: &str = include_str!("../shaders/cap.vert");
const CAP_FRAGMENT: &str = include_str!("../shaders/cap.frag");
const PICTURE: &str = include_str!("../shaders/picture.glsl");
const COPY_FRAGMENT: &str = include_str!("../shaders/copy.frag");
const SNOWMAN_VERTEX: &str = include_str!("../shaders/snowman.vert");
const SNOWMAN_FRAGMENT: &str = include_str!("../shaders/snowman.frag");
const WRITING_VERTEX: &str = include_str!("../shaders/writing.vert");
const WRITING_FRAGMENT: &str = include_str!("../shaders/writing.frag");
const ART: [&[u8]; 3] = [
    include_bytes!("../../assets/snowman/body.png"),
    include_bytes!("../../assets/snowman/arm.png"),
    include_bytes!("../../assets/snowman/hat.png"),
];
const SHARED: [&str; 7] = ["viewSize", "scale", "level", "range", "thickest", "veil", "haze"];

pub(super) struct Programs {
    lie: Program,
    show: Program,
    cap: Program,
    cap_vao: GLuint,
    noise: GLuint,
    copy: Program,
    snowman: Program,
    art: Option<[GLuint; 3]>,
    writing: Program,
}

type Target = (GLuint, GLuint, (i32, i32));

pub struct Painting {
    relief: GLuint,
    light: GLuint,
    dabs: GLuint,
    specks: GLuint,
    dabs_version: Option<u64>,
    dabs_size: (usize, usize),
    lie: Option<Target>,
    cache: Option<Target>,
    cached: bool,
    written: HashMap<String, (GLuint, Image)>,
    columns: GLuint,
    caps: Vec<Cap>,
    column_width: f32,
    range: [f32; 4],
    haze: [f32; 4],
}

pub struct Lying<'a> {
    pub level: f32,
    pub veil: f32,
    pub dabs: &'a [u8],
    pub specks: &'a [u8],
    pub dabs_size: (usize, usize),
    pub dabs_version: u64,
    pub dabs_area: [f32; 4],
}

fn shared_names(extra: &[&'static str]) -> Vec<&'static str> {
    SHARED.iter().chain(extra).copied().collect()
}

impl Renderer {
    fn picture_programs(&mut self) -> Result<(), String> {
        if self.picture_programs.is_some() {
            return Ok(());
        }
        let included = |source: &str| source.replace("#include \"picture.glsl\"", PICTURE);
        let gl = &self.gl;
        let programs = unsafe {
            let lie = program(gl, COVER_VERTEX, &included(LIE_FRAGMENT), &shared_names(&["dabsArea", "dabs", "relief", "specks", "noise"]))?;
            let show = program(gl, COVER_VERTEX, &included(SHOW_FRAGMENT), &shared_names(&["lie", "relief", "light"]))?;
            let cap = program(gl, CAP_VERTEX, &included(CAP_FRAGMENT), &shared_names(&["left", "columnWidth", "thickness", "near", "light"]))?;
            let mut cap_vao = 0;
            (gl.GenVertexArrays)(1, &mut cap_vao);
            let noise = texture(gl, gl::R8, gl::RED, 256, 256, &drawing::noise(), false, gl::REPEAT);
            let copy = program(gl, COVER_VERTEX, COPY_FRAGMENT, &["viewSize", "drawn"])?;
            let snowman = program(
                gl,
                SNOWMAN_VERTEX,
                SNOWMAN_FRAGMENT,
                &["viewSize", "rect", "matrix", "offset", "picture", "alpha", "cut", "near", "nearness", "tint", "art", "relief"],
            )?;
            let writing = program(gl, WRITING_VERTEX, WRITING_FRAGMENT, &["viewSize", "rect", "words"])?;
            Programs { lie, show, cap, cap_vao, noise, copy, snowman, art: None, writing }
        };
        self.picture_programs = Some(programs);
        Ok(())
    }

    pub fn paint(&mut self, scene: &Scene, column_width: f32) -> Result<Painting, String> {
        self.picture_programs()?;
        let gl = &self.gl;
        let relief = &scene.relief;
        let light = &scene.light;
        unsafe {
            let relief_texture = texture(gl, gl::RGBA8 as GLint, gl::RGBA, relief.width, relief.height, &relief.packed(), true, gl::CLAMP_TO_EDGE);
            let light_texture = texture(gl, gl::RGBA8 as GLint, gl::RGBA, light.width, light.height, &light.pixels, false, gl::CLAMP_TO_EDGE);
            let dabs = texture(gl, gl::R8, gl::RED, 1, 1, &[0], false, gl::CLAMP_TO_EDGE);
            let specks = texture(gl, gl::R8, gl::RED, 1, 1, &[0], false, gl::CLAMP_TO_EDGE);
            let (columns, caps) = drawing::caps(&scene.ridges, column_width);
            let values: Vec<f32> = columns.iter().flat_map(|column| column.iter().chain(column).copied()).collect();
            let mut buffer = 0;
            (gl.GenBuffers)(1, &mut buffer);
            (gl.BindBuffer)(gl::ARRAY_BUFFER, buffer);
            (gl.BufferData)(gl::ARRAY_BUFFER, size_of_val(values.as_slice()) as isize, values.as_ptr().cast(), gl::STATIC_DRAW);
            let haze = scene.light.haze;
            super::check(gl, "tapeta")?;
            Ok(Painting {
                relief: relief_texture,
                light: light_texture,
                dabs,
                specks,
                dabs_version: None,
                dabs_size: (1, 1),
                lie: None,
                cache: None,
                cached: false,
                written: HashMap::new(),
                columns: buffer,
                caps,
                column_width,
                range: [scene.terrain.far, scene.terrain.close, GROUND, 0.0],
                haze: [haze[0], haze[1], haze[2], 1.0],
            })
        }
    }

    pub fn unpaint(&self, painting: Painting) {
        let gl = &self.gl;
        unsafe {
            for texture in [painting.relief, painting.light, painting.dabs, painting.specks] {
                (gl.DeleteTextures)(1, &texture);
            }
            for (texture, _) in painting.written.into_values() {
                (gl.DeleteTextures)(1, &texture);
            }
            for (texture, framebuffer, _) in painting.lie.into_iter().chain(painting.cache) {
                (gl.DeleteFramebuffers)(1, &framebuffer);
                (gl.DeleteTextures)(1, &texture);
            }
            (gl.DeleteBuffers)(1, &painting.columns);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_picture(
        &mut self,
        size: (i32, i32),
        painting: &mut Painting,
        lying: &Lying,
        view: [f32; 2],
        snowmen: &[Drawing],
        words: &[Shown],
        fonts: &mut dyn Typesetter,
        generation: u64,
    ) -> Result<(), String> {
        self.picture_programs()?;
        let programs = self.picture_programs.as_ref().expect("made");
        let gl = &self.gl;
        let half = ((size.0 / 2).max(1), (size.1 / 2).max(1));
        unsafe {
            (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 1);
            if painting.dabs_version != Some(lying.dabs_version) && lying.dabs.len() >= lying.dabs_size.0 * lying.dabs_size.1 && lying.dabs_size.0 > 0
            {
                let (width, height) = (lying.dabs_size.0 as i32, lying.dabs_size.1 as i32);
                for (texture, values) in [(painting.dabs, lying.dabs), (painting.specks, lying.specks)] {
                    (gl.BindTexture)(gl::TEXTURE_2D, texture);
                    if painting.dabs_size == lying.dabs_size {
                        (gl.TexSubImage2D)(gl::TEXTURE_2D, 0, 0, 0, width, height, gl::RED, gl::UNSIGNED_BYTE, values.as_ptr().cast());
                    } else {
                        (gl.TexImage2D)(gl::TEXTURE_2D, 0, gl::R8, width, height, 0, gl::RED, gl::UNSIGNED_BYTE, values.as_ptr().cast());
                    }
                }
                painting.dabs_size = lying.dabs_size;
                painting.dabs_version = Some(lying.dabs_version);
            }
            if painting.lie.is_none_or(|(_, _, made)| made != half) {
                if let Some((texture, framebuffer, _)) = painting.lie.take() {
                    (gl.DeleteFramebuffers)(1, &framebuffer);
                    (gl.DeleteTextures)(1, &texture);
                }
                painting.lie = Some(target(gl, half));
            }
            let whole = (size.0.max(1), size.1.max(1));
            if painting.cache.is_none_or(|(_, _, made)| made != whole) {
                if let Some((texture, framebuffer, _)) = painting.cache.take() {
                    (gl.DeleteFramebuffers)(1, &framebuffer);
                    (gl.DeleteTextures)(1, &texture);
                }
                painting.cache = Some(target(gl, whole));
            }
            let (_, cache, _) = painting.cache.expect("made");
            let (lie, framebuffer, _) = painting.lie.expect("made");
            let level = lying.level;
            let (amount, thickest) = (drawing::amount(level), drawing::thickest(level));
            let scale = size.0 as f32 / view[0].max(1.0);
            let shared = |p: &Program| {
                (gl.UseProgram)(p.id);
                (gl.Uniform2f)(p.at("viewSize"), view[0], view[1]);
                (gl.Uniform1f)(p.at("scale"), scale);
                (gl.Uniform1f)(p.at("level"), amount);
                (gl.Uniform4fv)(p.at("range"), 1, painting.range.as_ptr());
                (gl.Uniform1f)(p.at("thickest"), thickest);
                (gl.Uniform1f)(p.at("veil"), lying.veil);
                (gl.Uniform4fv)(p.at("haze"), 1, painting.haze.as_ptr());
            };
            let bind = |unit: u32, texture: GLuint| {
                (gl.ActiveTexture)(gl::TEXTURE0 + unit);
                (gl.BindTexture)(gl::TEXTURE_2D, texture);
            };
            (gl.BindVertexArray)(self.empty_vao);
            (gl.Disable)(gl::BLEND);
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, framebuffer);
            (gl.Viewport)(0, 0, half.0, half.1);
            (gl.ClearColor)(0.0, 0.0, 0.0, 0.0);
            (gl.Clear)(gl::COLOR_BUFFER_BIT);
            let lie_program = &programs.lie;
            shared(lie_program);
            (gl.Uniform4fv)(lie_program.at("dabsArea"), 1, lying.dabs_area.as_ptr());
            for (unit, name, texture) in
                [(0, "dabs", painting.dabs), (1, "relief", painting.relief), (2, "specks", painting.specks), (3, "noise", programs.noise)]
            {
                bind(unit, texture);
                (gl.Uniform1i)(lie_program.at(name), unit as i32);
            }
            (gl.DrawArrays)(gl::TRIANGLES, 0, 3);
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, cache);
            (gl.Viewport)(0, 0, size.0, size.1);
            (gl.Clear)(gl::COLOR_BUFFER_BIT);
            (gl.Enable)(gl::BLEND);
            (gl.BlendFuncSeparate)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            let show = &programs.show;
            shared(show);
            for (unit, name, texture) in [(0, "lie", lie), (1, "relief", painting.relief), (2, "light", painting.light)] {
                bind(unit, texture);
                (gl.Uniform1i)(show.at(name), unit as i32);
            }
            (gl.DrawArrays)(gl::TRIANGLES, 0, 3);
            if !painting.caps.is_empty() {
                let cap = &programs.cap;
                shared(cap);
                bind(2, painting.light);
                (gl.Uniform1i)(cap.at("light"), 2);
                (gl.Uniform1f)(cap.at("columnWidth"), painting.column_width);
                (gl.BindVertexArray)(programs.cap_vao);
                (gl.BindBuffer)(gl::ARRAY_BUFFER, painting.columns);
                (gl.EnableVertexAttribArray)(0);
                for one in &painting.caps {
                    let thickness = drawing::cap_thickness(level, one.near);
                    (gl.Uniform1f)(cap.at("left"), one.left);
                    (gl.Uniform1f)(cap.at("thickness"), thickness);
                    (gl.Uniform1f)(cap.at("near"), one.near);
                    (gl.VertexAttribPointer)(0, 4, gl::FLOAT, 0, 16, (one.first * 2 * 16) as *const std::ffi::c_void);
                    (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, (one.count * 2) as i32);
                }
            }
            (gl.BindVertexArray)(0);
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, 0);
            (gl.ActiveTexture)(gl::TEXTURE0);
            (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
        }
        painting.cached = true;
        self.present_picture(size, painting, view, snowmen, words, fonts, generation)
    }

    pub fn uncache(&self, painting: &mut Painting) {
        painting.cached = false;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn present_picture(
        &mut self,
        size: (i32, i32),
        painting: &mut Painting,
        view: [f32; 2],
        snowmen: &[Drawing],
        words: &[Shown],
        fonts: &mut dyn Typesetter,
        generation: u64,
    ) -> Result<(), String> {
        self.picture_programs()?;
        let scale = size.0 as f32 / view[0].max(1.0);
        self.write(painting, scale, words, fonts, generation);
        if !snowmen.is_empty() && self.picture_programs.as_ref().is_some_and(|programs| programs.art.is_none()) {
            let art = [self.picture(ART[0], true), self.picture(ART[1], true), self.picture(ART[2], true)];
            if let [Some(body), Some(arm), Some(hat)] = art {
                self.picture_programs.as_mut().expect("made").art = Some([body.0, arm.0, hat.0]);
            }
        }
        let programs = self.picture_programs.as_ref().expect("made");
        let gl = &self.gl;
        unsafe {
            (gl.BindFramebuffer)(gl::FRAMEBUFFER, 0);
            (gl.Viewport)(0, 0, size.0, size.1);
            (gl.ClearColor)(0.0, 0.0, 0.0, 0.0);
            (gl.Clear)(gl::COLOR_BUFFER_BIT);
            (gl.BindVertexArray)(self.empty_vao);
            if painting.cached
                && let Some((drawn, _, _)) = painting.cache
            {
                (gl.Disable)(gl::BLEND);
                let copy = &programs.copy;
                (gl.UseProgram)(copy.id);
                (gl.Uniform2f)(copy.at("viewSize"), view[0], view[1]);
                (gl.ActiveTexture)(gl::TEXTURE0);
                (gl.BindTexture)(gl::TEXTURE_2D, drawn);
                (gl.Uniform1i)(copy.at("drawn"), 0);
                (gl.DrawArrays)(gl::TRIANGLES, 0, 3);
            }
            if let Some(art) = programs.art {
                (gl.Enable)(gl::BLEND);
                (gl.BlendFuncSeparate)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                let snowman = &programs.snowman;
                (gl.UseProgram)(snowman.id);
                (gl.Uniform2f)(snowman.at("viewSize"), view[0], view[1]);
                (gl.ActiveTexture)(gl::TEXTURE1);
                (gl.BindTexture)(gl::TEXTURE_2D, painting.relief);
                (gl.Uniform1i)(snowman.at("relief"), 1);
                (gl.Uniform1i)(snowman.at("art"), 0);
                (gl.ActiveTexture)(gl::TEXTURE0);
                for figure in snowmen {
                    (gl.Uniform1f)(snowman.at("near"), figure.near);
                    (gl.Uniform1f)(snowman.at("nearness"), figure.nearness);
                    (gl.Uniform3fv)(snowman.at("tint"), 1, figure.tint.as_ptr());
                    for part in &figure.parts {
                        let texture = match part.picture {
                            Picture::Body => art[0],
                            Picture::Arm => art[1],
                            Picture::Hat => art[2],
                        };
                        (gl.BindTexture)(gl::TEXTURE_2D, texture);
                        (gl.Uniform4fv)(snowman.at("rect"), 1, part.rect.as_ptr());
                        (gl.Uniform4fv)(snowman.at("matrix"), 1, part.matrix.as_ptr());
                        (gl.Uniform2fv)(snowman.at("offset"), 1, part.offset.as_ptr());
                        (gl.Uniform4fv)(snowman.at("picture"), 1, part.whole.as_ptr());
                        (gl.Uniform1f)(snowman.at("alpha"), part.alpha);
                        (gl.Uniform4fv)(snowman.at("cut"), 1, part.cut.as_ptr());
                        (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, 4);
                    }
                }
            }
            if !words.is_empty() {
                (gl.Enable)(gl::BLEND);
                (gl.BlendFuncSeparate)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA, gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                let writing = &programs.writing;
                (gl.UseProgram)(writing.id);
                (gl.Uniform2f)(writing.at("viewSize"), view[0], view[1]);
                (gl.Uniform1i)(writing.at("words"), 0);
                (gl.ActiveTexture)(gl::TEXTURE0);
                for shown in words {
                    let Some((texture, image)) = painting.written.get(&written_key(&shown.writing.key, scale, generation)) else { continue };
                    (gl.BindTexture)(gl::TEXTURE_2D, *texture);
                    (gl.Uniform4fv)(writing.at("rect"), 1, image.rect(shown.at, shown.hang).as_ptr());
                    (gl.DrawArrays)(gl::TRIANGLE_STRIP, 0, 4);
                }
            }
            (gl.BindVertexArray)(0);
            (gl.BlendFunc)(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            super::check(gl, "rysowanie tapety")
        }
    }

    fn write(&mut self, painting: &mut Painting, scale: f32, words: &[Shown], fonts: &mut dyn Typesetter, generation: u64) {
        let gl = &self.gl;
        let wanted: Vec<String> = words.iter().map(|shown| written_key(&shown.writing.key, scale, generation)).collect();
        painting.written.retain(|key, (texture, _)| {
            let keep = wanted.contains(key);
            if !keep {
                unsafe { (gl.DeleteTextures)(1, texture) };
            }
            keep
        });
        for (shown, key) in words.iter().zip(wanted) {
            if painting.written.contains_key(&key) {
                continue;
            }
            let mut image = shown.writing.image(fonts, scale);
            let made = unsafe { texture(gl, gl::RGBA8 as GLint, gl::RGBA, image.width, image.height, &image.pixels, false, gl::CLAMP_TO_EDGE) };
            image.pixels = Vec::new();
            painting.written.insert(key, (made, image));
        }
    }
}

fn written_key(key: &str, scale: f32, generation: u64) -> String {
    format!("{key}@{scale}#{generation}")
}

unsafe fn target(gl: &gl::Gl, size: (i32, i32)) -> Target {
    unsafe {
        let texture = texture(gl, gl::RGBA8 as GLint, gl::RGBA, size.0 as usize, size.1 as usize, &[], false, gl::CLAMP_TO_EDGE);
        let mut framebuffer = 0;
        (gl.GenFramebuffers)(1, &mut framebuffer);
        (gl.BindFramebuffer)(gl::FRAMEBUFFER, framebuffer);
        (gl.FramebufferTexture2D)(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, texture, 0);
        (texture, framebuffer, size)
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn texture(gl: &gl::Gl, internal: GLint, format: u32, width: usize, height: usize, pixels: &[u8], mipmapped: bool, wrap: GLint) -> GLuint {
    unsafe {
        let mut texture = 0;
        (gl.GenTextures)(1, &mut texture);
        (gl.BindTexture)(gl::TEXTURE_2D, texture);
        (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 1);
        let data = if pixels.is_empty() { std::ptr::null() } else { pixels.as_ptr().cast() };
        (gl.TexImage2D)(gl::TEXTURE_2D, 0, internal, width.max(1) as i32, height.max(1) as i32, 0, format, gl::UNSIGNED_BYTE, data);
        (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, if mipmapped { gl::LINEAR_MIPMAP_LINEAR } else { gl::LINEAR });
        (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR);
        (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, wrap);
        (gl.TexParameteri)(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, wrap);
        if mipmapped {
            (gl.GenerateMipmap)(gl::TEXTURE_2D);
        }
        (gl.PixelStorei)(gl::UNPACK_ALIGNMENT, 4);
        texture
    }
}
