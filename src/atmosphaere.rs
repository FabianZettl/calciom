//! Stadium atmosphere behind the pages (Settings › Features › extras): two slowly breathing floodlight cones in the
//! club's colour, a soft vignette and a little film grain, drawn by one fragment shader over the empty background.
//! Cards and text are drawn on top as before, so they stay sharp. Off in the OLED theme (true black stays black).
use macroquad::prelude::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformType};
use std::cell::RefCell;

const VS: &str = r#"#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); }"#;
const FS: &str = r#"#version 100
precision mediump float;
uniform vec2 Size; uniform float Time; uniform vec3 Grund; uniform vec3 Verein; uniform float Staerke; uniform float Deckung;
// without sin(): its result for large arguments is undefined on some drivers (half the window turned black)
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
// a light cone from `o` towards `d`: bright along its axis, fading with angle and distance
float kegel(vec2 p, vec2 o, vec2 d, float breite) {
  vec2 v = p - o; float l = length(v); float c = dot(v / max(l, 0.001), d);
  return smoothstep(1.0 - breite, 1.0, c) * exp(-l * 0.9);
}
void main() {
  vec2 p = gl_FragCoord.xy / Size; p.x *= Size.x / Size.y; float w = Size.x / Size.y;
  float atem = 0.85 + 0.15 * sin(Time * 0.35);
  float l = kegel(p, vec2(-0.05, 1.08), normalize(vec2(0.55, -0.75)), 0.06 + 0.01 * sin(Time * 0.21))
          + kegel(p, vec2(w + 0.05, 1.08), normalize(vec2(-0.55, -0.75)), 0.06 + 0.01 * sin(Time * 0.17 + 1.3));
  vec3 licht = mix(vec3(1.0), Verein, 0.55) * l * atem;
  vec2 m = gl_FragCoord.xy / Size - 0.5; float vign = 1.0 - dot(m, m) * 0.9;
  float korn = (hash(gl_FragCoord.xy + fract(Time) * 61.0) - 0.5) * 0.025;
  vec3 c = Grund * max(mix(1.0, vign, Staerke), 0.0) + licht * 0.22 * Staerke + korn * Staerke;
  gl_FragColor = vec4(c, Deckung);
}"#;

thread_local! { static MAT: RefCell<Option<Material>> = const { RefCell::new(None) }; }

/// Draws the atmosphere over the whole window. `staerke` 1 for the dark theme, less for the light one, 0 draws nothing;
/// `deckung` below 1 lets the page show through (full-screen moments).
pub fn zeichnen(grund: Color, verein: Color, staerke: f32, deckung: f32) {
    if staerke <= 0.0 { return; }
    MAT.with(|m| {
        let mut m = m.borrow_mut();
        let mat = m.get_or_insert_with(|| {
            let uniforms = [("Size", UniformType::Float2), ("Time", UniformType::Float1), ("Grund", UniformType::Float3), ("Verein", UniformType::Float3), ("Staerke", UniformType::Float1), ("Deckung", UniformType::Float1)] // roh
                .into_iter().map(|(n, t)| UniformDesc::new(n, t)).collect();
            let pipeline_params = PipelineParams { color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha))), ..Default::default() };
            load_material(ShaderSource::Glsl { vertex: VS, fragment: FS }, MaterialParams { uniforms, pipeline_params, ..Default::default() }).expect("atmosphere shader")
        });
        mat.set_uniform("Size", vec2(screen_width() * screen_dpi_scale(), screen_height() * screen_dpi_scale())); // roh
        mat.set_uniform("Time", get_time() as f32); // roh
        mat.set_uniform("Grund", vec3(grund.r, grund.g, grund.b)); // roh
        mat.set_uniform("Verein", vec3(verein.r, verein.g, verein.b)); // roh
        mat.set_uniform("Staerke", staerke); // roh
        mat.set_uniform("Deckung", deckung); // roh
        gl_use_material(mat);
        draw_rectangle(0.0, 0.0, crate::ui::breite(), crate::ui::hoehe(), WHITE);
        gl_use_default_material();
    });
}

/// The night stadium behind a full-screen moment (celebration, draw) in `farbe`; without the feature the old dark veil.
pub fn buehne(an: bool, farbe: Color) {
    if an { zeichnen(Color::new(0.03, 0.035, 0.045, 1.0), farbe, 2.0, 0.92); }
    else { draw_rectangle(0.0, 0.0, crate::ui::breite(), crate::ui::hoehe(), Color::new(0.0, 0.0, 0.0, 0.8)); }
}
