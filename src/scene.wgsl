// Ported from TOOL-Emberwood/wallpaper.js. Artwork coordinates are 1672 x 941.
// Blending is done on raw sRGB values, as the browser canvases did.
// slow_* drive the painting, which refreshes less often than the fire. Both layers
// share them, so the two match where they meet.
struct Globals { scene: vec2f, offset: vec2f, time: f32, wind: f32, slow_time: f32, slow_wind: f32, characters: f32 }
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var art: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}

fn hash(p: vec2f) -> f32 { return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2f) -> f32 {
  let i = floor(p); var f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), f.x),
             mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), f.x), f.y);
}
fn fbm(p: vec2f) -> f32 {
  return 0.55 * noise(p) + 0.27 * noise(p * 2.03) + 0.13 * noise(p * 4.09) + 0.05 * noise(p * 8.1);
}
fn oval(p: vec2f, c: vec2f, r: vec2f) -> f32 { return 1.0 - smoothstep(0.45, 1.0, length((p - c) / r)); }

fn living(uv: vec2f) -> vec3f {
  let p = uv * vec2f(1672.0, 941.0); let t = g.slow_time; var d = vec2f(0.0);
  let left = oval(p, vec2f(546.0, 505.0), vec2f(125.0, 156.0));
  let right = oval(p, vec2f(1149.0, 526.0), vec2f(114.0, 153.0));
  let bl = sin(t * 1.28); let br = sin(t * 1.11 + 2.1);
  d.y += g.characters * (left * bl * 1.9 + right * br * 1.6);
  d.x += g.characters * (left * (p.x - 550.0) * 0.005 * bl + right * (p.x - 1150.0) * 0.005 * br);
  let nl = pow(max(0.0, sin(t * 0.19 + 0.5)), 12.0);
  let nr = pow(max(0.0, sin(t * 0.16 + 2.2)), 14.0);
  d += g.characters * (oval(p, vec2f(579.0, 441.0), vec2f(64.0, 74.0)) * vec2f(-1.4, 2.4) * nl
                     + oval(p, vec2f(1146.0, 467.0), vec2f(59.0, 70.0)) * vec2f(1.3, 2.2) * nr);
  let canopy = oval(p, vec2f(562.0, 85.0), vec2f(268.0, 167.0)) + oval(p, vec2f(1335.0, 186.0), vec2f(224.0, 249.0));
  let fern = oval(p, vec2f(229.0, 611.0), vec2f(219.0, 139.0)) + oval(p, vec2f(1500.0, 694.0), vec2f(160.0, 138.0));
  d.x -= g.slow_wind * (canopy * 2.8 + fern * 1.8);
  d.y += g.slow_wind * (canopy * 0.55 + fern * 0.7) * sin(p.x * 0.015 + t * 0.8);
  return textureSampleLevel(art, samp, uv + d / vec2f(1672.0, 941.0), 0.0).rgb;
}

fn fire(uv: vec2f) -> vec4f {
  let y = (0.797 - uv.y) / 0.215; var x = (uv.x - 0.51) / 0.057;
  // Most of the screen has no flame, so skip the noise there.
  if (y < -0.02 || y > 1.2 || abs(x) > 3.0) { return vec4f(0.0); }
  let t = g.time * 1.5;
  let warp = fbm(vec2f(x * 2.0, y * 3.0 - t * 2.0));
  x += sin(y * 8.0 - t * 2.0) * 0.15 * y + (warp - 0.5) * 0.95 * y - g.wind * y * 0.48;
  let n = fbm(vec2f(x * 3.2, y * 5.0 - t * 3.0));
  let density = 1.0 - abs(x) / max(0.05, 1.0 - y * 0.75) - y * 0.75 + (n - 0.5) * 1.35;
  let mask = smoothstep(-0.018, 0.045, y) * (1.0 - smoothstep(0.9, 1.2, y));
  let hot = clamp(density * 0.85 + (1.0 - y) * 0.22, 0.0, 1.0);
  var col = mix(vec3f(1.0, 0.12, 0.005), vec3f(1.0, 0.62, 0.04), smoothstep(0.15, 0.62, hot));
  col = mix(col, vec3f(1.0, 0.97, 0.62), smoothstep(0.65, 1.0, hot));
  return vec4f(col, smoothstep(0.04, 0.28, density) * mask * 0.95);
}

fn glow(base: vec3f, p: vec2f, c: vec2f, r: f32, col: vec3f, a: f32) -> vec3f {
  let k = max(0.0, 1.0 - distance(p, c) / r);
  return base + col * k * k * a * (1.0 - base);
}

@fragment fn fs_painting(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  return vec4f(living((pos.xy - g.offset) / g.scene), 1.0);
}

@fragment fn fs_hearth(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let uv = (pos.xy - g.offset) / g.scene; let p = uv * vec2f(1672.0, 941.0);
  var c = living(uv);
  let f = fire(uv);
  c = mix(c, f.rgb, f.a);
  let pulse = 0.065 + 0.018 * sin(g.time * 7.0) + 0.013 * sin(g.time * 11.7);
  c = glow(c, p, vec2f(852.0, 724.0), 270.0, vec3f(1.0, 0.373, 0.039), pulse);
  c = glow(c, p, vec2f(852.0, 708.0), 90.0, vec3f(1.0, 0.467, 0.078), 0.15);
  return vec4f(c, 1.0);
}
