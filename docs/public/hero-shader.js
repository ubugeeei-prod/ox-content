// Ox Content docs — landing hero backdrop.
//
// A slowly drifting topographic map: contour lines of a domain-warped simplex
// field, drawn in the page's own text colour on a transparent canvas so the
// page background shows through. Lines bend away from the pointer and pick up
// a trace of the logo blue there. WebGL2 only; anything else keeps the plain
// background. Pauses off-screen and in background tabs, and draws one still
// frame under prefers-reduced-motion.

const VERT = `#version 300 es
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

const FRAG = `#version 300 es
precision highp float;
uniform vec2 uRes;
uniform float uTime;
uniform vec2 uPointer;
uniform float uPointerOn;
uniform vec3 uInk;
uniform vec3 uAccent;
uniform float uStrength;
out vec4 outColor;

vec3 mod289(vec3 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec4 mod289(vec4 x) { return x - floor(x * (1.0 / 289.0)) * 289.0; }
vec4 permute(vec4 x) { return mod289(((x * 34.0) + 10.0) * x); }
vec4 taylorInvSqrt(vec4 r) { return 1.79284291400159 - 0.85373472095314 * r; }

// 3D simplex noise (Ashima Arts / Stefan Gustavson, MIT).
float snoise(vec3 v) {
  const vec2 C = vec2(1.0 / 6.0, 1.0 / 3.0);
  const vec4 D = vec4(0.0, 0.5, 1.0, 2.0);
  vec3 i = floor(v + dot(v, C.yyy));
  vec3 x0 = v - i + dot(i, C.xxx);
  vec3 g = step(x0.yzx, x0.xyz);
  vec3 l = 1.0 - g;
  vec3 i1 = min(g.xyz, l.zxy);
  vec3 i2 = max(g.xyz, l.zxy);
  vec3 x1 = x0 - i1 + C.xxx;
  vec3 x2 = x0 - i2 + C.yyy;
  vec3 x3 = x0 - D.yyy;
  i = mod289(i);
  vec4 p = permute(permute(permute(
    i.z + vec4(0.0, i1.z, i2.z, 1.0))
    + i.y + vec4(0.0, i1.y, i2.y, 1.0))
    + i.x + vec4(0.0, i1.x, i2.x, 1.0));
  float n_ = 0.142857142857;
  vec3 ns = n_ * D.wyz - D.xzx;
  vec4 j = p - 49.0 * floor(p * ns.z * ns.z);
  vec4 x_ = floor(j * ns.z);
  vec4 y_ = floor(j - 7.0 * x_);
  vec4 x = x_ * ns.x + ns.yyyy;
  vec4 y = y_ * ns.x + ns.yyyy;
  vec4 h = 1.0 - abs(x) - abs(y);
  vec4 b0 = vec4(x.xy, y.xy);
  vec4 b1 = vec4(x.zw, y.zw);
  vec4 s0 = floor(b0) * 2.0 + 1.0;
  vec4 s1 = floor(b1) * 2.0 + 1.0;
  vec4 sh = -step(h, vec4(0.0));
  vec4 a0 = b0.xzyw + s0.xzyw * sh.xxyy;
  vec4 a1 = b1.xzyw + s1.xzyw * sh.zzww;
  vec3 p0 = vec3(a0.xy, h.x);
  vec3 p1 = vec3(a0.zw, h.y);
  vec3 p2 = vec3(a1.xy, h.z);
  vec3 p3 = vec3(a1.zw, h.w);
  vec4 norm = taylorInvSqrt(vec4(dot(p0, p0), dot(p1, p1), dot(p2, p2), dot(p3, p3)));
  p0 *= norm.x; p1 *= norm.y; p2 *= norm.z; p3 *= norm.w;
  vec4 m = max(0.5 - vec4(dot(x0, x0), dot(x1, x1), dot(x2, x2), dot(x3, x3)), 0.0);
  m = m * m;
  return 105.0 * dot(m * m, vec4(dot(p0, x0), dot(p1, x1), dot(p2, x2), dot(p3, x3)));
}

float field(vec2 p, float t) {
  vec2 q = vec2(snoise(vec3(p * 0.55, t)), snoise(vec3(p * 0.55 + 5.2, t)));
  return snoise(vec3(p * 0.8 + q * 0.7, t * 0.7)) * 0.7
       + snoise(vec3(p * 1.7 + q, t * 1.1)) * 0.22;
}

void main() {
  float unit = min(uRes.x, uRes.y);
  vec2 uv = gl_FragCoord.xy / unit;
  vec2 pointer = uPointer / unit;

  // Push the terrain away from the pointer.
  vec2 toP = uv - pointer;
  float d2 = dot(toP, toP);
  float near = exp(-d2 * 7.0) * uPointerOn;
  vec2 p = uv * 1.35 + toP * 0.35 * near;

  float f = field(p, uTime * 0.035) * 9.0;
  float w = fwidth(f);
  float dist = abs(fract(f - 0.5) - 0.5);
  float line = 1.0 - smoothstep(0.0, w * 1.15, dist);
  float major = 1.0 - step(0.5, mod(floor(f + 0.5), 4.0));

  float alpha = line * mix(0.085, 0.2, major) * uStrength;
  alpha *= 1.0 + near * 1.6;
  vec3 color = mix(uInk, uAccent, clamp(near * 1.4, 0.0, 0.85));
  outColor = vec4(color * alpha, alpha);
}`;

const ACCENT = [0.36, 0.62, 1.0];
const FRAME_MS = 1000 / 30;

function mount() {
  const hero = document.querySelector(".entry-page .hero");
  if (!hero || hero.querySelector(".hero-shader")) return;

  const canvas = document.createElement("canvas");
  canvas.className = "hero-shader";
  canvas.setAttribute("aria-hidden", "true");
  const gl = canvas.getContext("webgl2", {
    alpha: true,
    premultipliedAlpha: true,
    antialias: false,
    powerPreference: "low-power",
  });
  if (!gl) return;

  const program = link(gl, VERT, FRAG);
  if (!program) return;
  hero.prepend(canvas);
  gl.useProgram(program);
  const u = (name) => gl.getUniformLocation(program, name);
  const uniforms = {
    res: u("uRes"),
    time: u("uTime"),
    pointer: u("uPointer"),
    pointerOn: u("uPointerOn"),
    ink: u("uInk"),
    accent: u("uAccent"),
    strength: u("uStrength"),
  };
  gl.uniform3fv(uniforms.accent, ACCENT);
  gl.bindVertexArray(gl.createVertexArray());

  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const state = {
    time: 12,
    last: 0,
    visible: true,
    raf: 0,
    pointer: { x: -1e4, y: -1e4, on: 0 },
    target: { x: -1e4, y: -1e4, on: 0 },
  };

  const applyTheme = () => {
    const ink = readRgb(getComputedStyle(document.body).color);
    const dark = ink[0] + ink[1] + ink[2] > 1.5;
    gl.uniform3fv(uniforms.ink, ink);
    gl.uniform1f(uniforms.strength, dark ? 1 : 0.9);
    draw();
  };

  const resize = () => {
    const dpr = Math.min(devicePixelRatio || 1, 1.75);
    const width = Math.max(1, Math.round(canvas.clientWidth * dpr));
    const height = Math.max(1, Math.round(canvas.clientHeight * dpr));
    if (canvas.width === width && canvas.height === height) return;
    canvas.width = width;
    canvas.height = height;
    gl.viewport(0, 0, width, height);
    gl.uniform2f(uniforms.res, width, height);
    draw();
  };

  function draw() {
    const { pointer } = state;
    const dpr = canvas.width / Math.max(1, canvas.clientWidth);
    gl.uniform1f(uniforms.time, state.time);
    gl.uniform2f(uniforms.pointer, pointer.x * dpr, (canvas.clientHeight - pointer.y) * dpr);
    gl.uniform1f(uniforms.pointerOn, pointer.on);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    canvas.classList.add("is-ready");
  }

  const frame = (now) => {
    state.raf = requestAnimationFrame(frame);
    const elapsed = now - state.last;
    if (elapsed < FRAME_MS) return;
    state.last = now;
    state.time += Math.min(elapsed, 100) / 1000;
    const { pointer, target } = state;
    pointer.x += (target.x - pointer.x) * 0.12;
    pointer.y += (target.y - pointer.y) * 0.12;
    pointer.on += (target.on - pointer.on) * 0.08;
    draw();
  };

  const sync = () => {
    const run = state.visible && !document.hidden && !reduced.matches;
    if (run && !state.raf) {
      state.last = performance.now();
      state.raf = requestAnimationFrame(frame);
    } else if (!run && state.raf) {
      cancelAnimationFrame(state.raf);
      state.raf = 0;
    }
  };

  addEventListener(
    "pointermove",
    (event) => {
      if (event.pointerType !== "mouse") return;
      const rect = canvas.getBoundingClientRect();
      const x = event.clientX - rect.left;
      const y = event.clientY - rect.top;
      const inside = y >= 0 && y <= rect.height;
      if (state.target.on === 0 && inside) {
        state.pointer.x = x;
        state.pointer.y = y;
      }
      state.target.x = x;
      state.target.y = y;
      state.target.on = inside ? 1 : 0;
    },
    { passive: true },
  );
  document.documentElement.addEventListener("pointerleave", () => {
    state.target.on = 0;
  });

  new ResizeObserver(resize).observe(canvas);
  new IntersectionObserver(([entry]) => {
    state.visible = entry.isIntersecting;
    sync();
  }).observe(canvas);
  document.addEventListener("visibilitychange", sync);
  reduced.addEventListener("change", sync);
  new MutationObserver(applyTheme).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme", "class"],
  });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", applyTheme);

  resize();
  applyTheme();
  sync();
}

function link(gl, vertSource, fragSource) {
  const program = gl.createProgram();
  for (const [type, source] of [
    [gl.VERTEX_SHADER, vertSource],
    [gl.FRAGMENT_SHADER, fragSource],
  ]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
      console.warn("[hero-shader]", gl.getShaderInfoLog(shader));
      return null;
    }
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    console.warn("[hero-shader]", gl.getProgramInfoLog(program));
    return null;
  }
  return program;
}

/** Resolves any CSS colour (rgb(), oklab(), color-mix() results) to linear 0–1 sRGB channels. */
function readRgb(cssColor) {
  const ctx = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
  if (!ctx) return [0.5, 0.5, 0.5];
  ctx.fillStyle = cssColor;
  ctx.fillRect(0, 0, 1, 1);
  const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
  return [r / 255, g / 255, b / 255];
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", mount, { once: true });
} else {
  mount();
}
