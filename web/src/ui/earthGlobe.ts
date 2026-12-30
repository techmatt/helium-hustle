// The turning Earth (596): a painted world map (`src/assets/globe/earth_map.webp`, built by
// experiments/results/596_space_view_scout_hunts_and_cards/earth/build_map.py) wrapped round a
// sphere and lit by a sun that stays put, so the continents move under the lit side, the night
// and the rim. Drawn by WebGL into a canvas of its own, which the Space field (spaceDraw.ts) and
// the arrival's battle (flock/world.ts) draw as they drew the still painting; null while it loads
// or without WebGL, and they draw that painting. Display only. Matt may drop it: this file, its
// map, those two calls and debugHook.ts's `earth` are all of its code (its undo patch, which leaves
// the map to delete: that same experiments folder).

import mapUrl from '../assets/globe/earth_map.webp';

/** One turn, seconds of the page's time, whatever the game's speed. */
const TURN_S = 420;
/** Where it starts: the longitude facing the player (degrees), as the still painting has it, and
 * the latitude, which stays. */
const LON0 = -42;
const LAT0 = 13;
/** The canvas's side: what is drawn on screen in steps of `STEP` px (so it stays crisp and no zoom
 * resizes it each frame), `SIDE` at most; and the disc's radius in it, as the still painting's. */
const SIDE = 1280;
const STEP = 128;
const DISC = 0.968;

const VERT = `attribute vec2 p; varying vec2 v; void main() { v = p; gl_Position = vec4(p, 0.0, 1.0); }`;
const FRAG = `precision highp float;
varying vec2 v;
uniform sampler2D map;
uniform float lon, lat, disc, px;
const float PI = 3.14159265;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = p - i;
  f *= f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + 1.0), f.x), f.y);
}
void main() {
  vec2 q = v / disc;
  float r = length(q);
  float edge = 1.0 - smoothstep(1.0 - 1.5 * px, 1.0 + 0.5 * px, r);
  vec3 n = vec3(q, sqrt(max(0.0, 1.0 - r * r)));
  // The point of the map under it: tipped by the latitude, turned by the longitude.
  float sl = sin(lat), cl = cos(lat);
  vec3 w = vec3(n.x, n.y * cl + n.z * sl, n.z * cl - n.y * sl);
  float u = (atan(w.x, w.z) + lon) / (2.0 * PI) + 0.5;
  float t = 0.5 - asin(clamp(w.y, -1.0, 1.0)) / PI;
  vec3 c = texture2D(map, vec2(fract(u), t)).rgb;
  // The painting's own colors: a little less blue in the seas than the map's.
  float sea = smoothstep(0.08, 0.26, c.b - max(c.r, c.g * 0.82));
  float grey = dot(c, vec3(0.3, 0.55, 0.15));
  sea *= 1.0 - smoothstep(0.30, 0.52, grey); // a cloud's shaded side is blue too
  c = mix(c, vec3(grey) * vec3(1.02, 1.0, 1.12), 0.12 + 0.12 * sea);
  c = mix(c, c * vec3(1.35, 0.98, 1.0) + vec3(0.035, 0.03, 0.03), sea);
  // The sun, upper left and in front; warm where it is high, blue dusk toward the lower right.
  vec3 sun = normalize(vec3(-0.56, 0.52, 0.65));
  float day = smoothstep(-0.42, 0.78, dot(n, sun));
  vec3 light = mix(vec3(0.13, 0.17, 0.30), vec3(1.36, 1.25, 1.07), day);
  vec3 hot = normalize(vec3(-0.35, 0.33, 0.876));
  float h = max(0.0, dot(n, hot));
  light *= mix(vec3(1.0), vec3(1.26, 1.06, 0.72), 0.85 * pow(h, 6.0) * (1.0 - 0.8 * sea));
  c *= light;
  // Its glint on the water.
  float ripple = 0.6 + 0.8 * noise(q * vec2(9.0, 85.0)) * noise(q * vec2(23.0, 140.0) + 7.0);
  c = mix(c, vec3(0.95, 0.56, 0.22), sea * ripple * 0.72 * pow(h, 26.0));
  c += sea * ripple * vec3(0.6, 0.42, 0.18) * pow(h, 150.0);
  // The air at the edge: warm on the sun's side, blue all round, a thin bright rim.
  float air = pow(clamp(r, 0.0, 1.0), 7.0);
  float lit = smoothstep(-0.2, 0.9, dot(normalize(q + 1e-5), normalize(sun.xy)));
  c = mix(c, mix(vec3(0.10, 0.24, 0.46), vec3(1.0, 0.82, 0.62), lit), (0.34 + 0.24 * lit) * air);
  c += mix(vec3(0.03, 0.30, 0.55), vec3(0.35, 0.72, 0.78), lit) * smoothstep(0.978, 1.0, r);
  gl_FragColor = vec4(c, 1.0) * edge;
}`;

type Globe = { canvas: HTMLCanvasElement; draw: (turn: number, side: number) => void; ready: boolean; lost: boolean };
let globe: Globe | null | undefined;

function make(): Globe | null {
  if (typeof document === 'undefined') return null;
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = STEP;
  const gl = canvas.getContext('webgl', { alpha: true, premultipliedAlpha: true, antialias: false });
  if (!gl) return null;
  const prog = gl.createProgram();
  for (const [type, src] of [[gl.VERTEX_SHADER, VERT], [gl.FRAGMENT_SHADER, FRAG]] as const) {
    const s = gl.createShader(type);
    if (!s) return null;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    gl.attachShader(prog, s);
  }
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) return null;
  gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  const p = gl.getAttribLocation(prog, 'p');
  gl.enableVertexAttribArray(p);
  gl.vertexAttribPointer(p, 2, gl.FLOAT, false, 0, 0);
  const at = (name: string) => gl.getUniformLocation(prog, name);
  gl.uniform1f(at('disc'), DISC);
  gl.uniform1f(at('lat'), (LAT0 * Math.PI) / 180);
  const lon = at('lon');
  const px = at('px');
  const g: Globe = {
    canvas,
    ready: false,
    lost: false,
    draw: (turn, side) => {
      if (canvas.width !== side) {
        canvas.width = canvas.height = side;
        gl.viewport(0, 0, side, side);
      }
      gl.uniform1f(px, 2 / side);
      gl.uniform1f(lon, (LON0 * Math.PI) / 180 - turn * 2 * Math.PI);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    },
  };
  canvas.addEventListener('webglcontextlost', () => (g.lost = true));
  const im = new Image();
  im.onload = () => {
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, im);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    g.ready = true;
  };
  im.src = mapUrl;
  return g;
}

/** Turns made since the page opened, and the clock it last moved by. */
let turn = 0;
let last = 0;

/** The Earth to draw at `now` (ms, the caller's clock: one that stands still stops it) `size` of
 * `ctx`'s units across, a square picture framed as the still painting's; null: draw that. */
export function earthGlobe(ctx: CanvasRenderingContext2D, size: number, now: number): HTMLCanvasElement | null {
  if (globe === undefined) globe = make();
  // A gap, or another caller's clock, moves it by a frame's worth at most.
  turn += Math.min(100, Math.max(0, now - last)) / 1000 / TURN_S;
  last = now;
  if (!globe?.ready || globe.lost) return null;
  const t = ctx.getTransform();
  globe.draw(turn, Math.min(SIDE, Math.max(1, Math.ceil((size * Math.hypot(t.a, t.b)) / STEP)) * STEP));
  return globe.canvas;
}

/** Turns made so far (read by `hhDebug.earth()` for the browser check). */
export const earthTurn = (): number => turn;
