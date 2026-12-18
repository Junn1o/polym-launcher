/*
 * Liquid Glass: bộ kính lỏng dùng chung cho web, không cần thư viện nào.
 * Nạp bằng <script src> hoặc `import './liquid-glass.js'`, rồi dùng window.LiquidGlass.
 *
 *   const glass = LiquidGlass.create({ prefs: LiquidGlass.PRESETS.chuan });
 *   glass.setWallpaper({ day: url, night: url2 });
 *   glass.set({ blur: 12, fill: 40 });
 *
 * Đánh dấu trong HTML:
 *   data-glass="pane"  ô nội dung nằm trong trang    -> 1 canvas WebGL chung, nằm dưới các ô
 *   data-glass="nav"   thanh bên, sau lưng chỉ có hình nền -> canvas riêng, cuộn không phải vẽ lại
 *   data-glass="bar"   thanh nổi có nội dung trôi qua dưới -> backdrop-filter + bản đồ SVG
 *   data-glass="pop"   bảng bung ra, hộp thoại             -> backdrop-filter + bản đồ SVG
 */
(() => {
  const DEFAULTS = {
    on: true,
    panes: 'liquid', // 'liquid' = ô là kính lỏng, 'solid' = thẻ gần đặc
    blur: 0, //         mờ hình sau ô, px (0-40)
    fill: 45, //        độ đặc của ô, % (0-90)
    rim: 34, //         bề rộng dải bẻ cong, px (12-56; 1mm ~ 3,8px)
    clear: 60, //       độ trong của nav / bar / pop, % (0-100)
    lens: true, //      bật bẻ cong
    bend: 1.35, //      độ lệch ở sát mép, tính theo bề rộng dải
    bendPow: 2.4, //    độ dốc: lớn = phần bẻ dồn ra mép
    dispersion: 0.06, // tách màu ở mép (0 = không)
    saturate: 1.25, //  bù độ rực bị lớp phủ làm nhạt
    light: 1, //        độ mạnh viền bắt sáng
    solid: 10, //       khi panes = 'solid': thẻ trong bao nhiêu % (0-25)
    wallBlur: 0, //     mờ chính hình nền, px (0-24)
  };
  // 'chuan' là bộ số đang dùng thật. Các bộ còn lại là điểm xuất phát để chỉnh tiếp.
  const PRESETS = {
    chuan: {},
    trongVeo: { fill: 40, rim: 40, clear: 80, dispersion: 0.09 },
    suongMo: { blur: 18, fill: 38, rim: 30, clear: 40 },
    deDoc: { blur: 24, fill: 68, rim: 24, clear: 25 },
    nheMay: { panes: 'solid', lens: false, clear: 35 },
  };

  const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
  const root = document.documentElement;

  /* ---------- Hình học của dải bẻ cong ---------- */
  const bendAt = (u, p) => (u <= 0 ? 0 : p.bend * Math.pow(Math.min(1, u), p.bendPow));
  /** Ô nhỏ thì dải cong hẹp lại, để giữa ô luôn còn chỗ phẳng cho chữ. */
  const rimFor = (rim, w, h) => Math.min(rim, Math.min(w, h) * 0.4);

  /** Khoảng cách tới mép (âm ở trong) và hướng ra ngoài của hình chữ nhật bo góc. */
  function roundRect(px, py, w, h, r) {
    const cx = px - w / 2, cy = py - h / 2;
    const qx = Math.abs(cx) - (w / 2 - r), qy = Math.abs(cy) - (h / 2 - r);
    const sx = cx < 0 ? -1 : 1, sy = cy < 0 ? -1 : 1;
    if (qx > 0 && qy > 0) {
      const len = Math.hypot(qx, qy) || 1;
      return { d: len - r, nx: (sx * qx) / len, ny: (sy * qy) / len };
    }
    return qx > qy ? { d: qx - r, nx: sx, ny: 0 } : { d: qy - r, nx: 0, ny: sy };
  }

  /* ---------- Bộ vẽ WebGL2 ---------- */
  const VS = `#version 300 es
in vec2 a; uniform vec4 uRect; uniform vec2 uSize; out vec2 vP;
void main(){ vP = uRect.xy - 1. + a * (uRect.zw + 2.); vec2 c = vP / uSize * 2. - 1.; gl_Position = vec4(c.x, -c.y, 0., 1.); }`;
  const FS = `#version 300 es
precision highp float;
in vec2 vP; out vec4 o;
uniform vec4 uRect, uCover; uniform vec2 uOrigin; uniform vec3 uTint;
uniform float uR, uRim, uFill, uDark, uBend, uPow, uDisp, uSat, uLight;
uniform sampler2D uGlass, uLum;
const vec3 Y = vec3(.3, .59, .11);
float sd(vec2 q, float r){ return length(max(q, 0.)) + min(max(q.x, q.y), 0.) - r; }
vec2 uv(vec2 p){ return (p + uOrigin - uCover.xy) / uCover.zw + .5; }
void main(){
  vec2 hf = uRect.zw * .5, c = vP - uRect.xy - hf, s = vec2(c.x < 0. ? -1. : 1., c.y < 0. ? -1. : 1.);
  float d = sd(abs(c) - hf + uR, uR);
  float a = clamp(.5 - d, 0., 1.);
  if (a <= 0.) discard;
  // Hướng bẻ tính theo hình bo rộng hơn viền thật, để dải cong uốn mềm qua góc, không gãy chéo
  float rr = min(max(uR, uRim * 1.25), min(hf.x, hf.y));
  vec2 q = abs(c) - hf + rr, m = max(q, 0.);
  float dd = sd(q, rr);
  vec2 n = length(m) > 0. ? normalize(m) * s : (q.x > q.y ? vec2(s.x, 0.) : vec2(0., s.y));
  float u = clamp(1. + dd / max(uRim, 1.), 0., 1.);
  vec2 sh = -n * uRim * uBend * pow(u, uPow);
  // Cả tấm là một miếng kính: hình đã mờ ĐỀU từ trước (uGlass), ở đây chỉ bẻ cong.
  // Đừng trộn bản nét ở mép với bản mờ ở giữa: nhìn như mặt kính bị trầy.
  vec3 col = vec3(texture(uGlass, uv(vP + sh * (1. - uDisp))).r, texture(uGlass, uv(vP + sh)).g, texture(uGlass, uv(vP + sh * (1. + uDisp))).b);
  col = mix(vec3(dot(col, Y)), col, uSat);
  // Chỗ hình nền ngược sáng với chữ thì kính tự đặc thêm. Xét theo chỗ ĐỨNG, không theo điểm đã bẻ, để lớp phủ không loang ở mép
  float g = dot(texture(uLum, uv(vP)).rgb, Y);
  float need = uDark > .5 ? smoothstep(.3, .75, g) : 1. - smoothstep(.25, .7, g);
  col = mix(col, uTint, mix(uFill, max(uFill, min(.78, uFill * 1.65)), need));
  // Viền bắt sáng: đèn chiếu xéo, sáng ở góc trên trái và dưới phải
  float lit = pow(abs(dot(n, normalize(vec2(-.55, -.84)))), 2.5);
  float line = smoothstep(1.8, .2, -d), glow = u * u * u;
  col += uLight * ((uDark > .5 ? .5 : .75) * line * (.25 + .75 * lit) + (uDark > .5 ? .03 : .045) * glow * lit);
  col -= uLight * (uDark > .5 ? .04 : .025) * glow * (1. - lit);
  o = vec4(clamp(col, 0., 1.) * a, a);
}`;

  class Painter {
    constructor(canvas) {
      const gl = canvas.getContext('webgl2', { alpha: true, antialias: false, premultipliedAlpha: true });
      if (!gl) throw new Error('webgl2');
      this.canvas = canvas; this.gl = gl; this.loc = {}; this.tex = []; this.aspect = 1.6; this.ready = false;
      const prog = (this.prog = gl.createProgram());
      for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]]) {
        const sh = gl.createShader(type);
        gl.shaderSource(sh, src); gl.compileShader(sh); gl.attachShader(prog, sh);
        if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh) || 'shader');
      }
      gl.linkProgram(prog);
      if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error('shader');
      gl.useProgram(prog);
      for (const k of ['uRect', 'uSize', 'uR', 'uRim', 'uFill', 'uDark', 'uTint', 'uOrigin', 'uCover', 'uBend', 'uPow', 'uDisp', 'uSat', 'uLight', 'uGlass', 'uLum']) this.loc[k] = gl.getUniformLocation(prog, k);
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
      const a = gl.getAttribLocation(prog, 'a');
      gl.enableVertexAttribArray(a);
      gl.vertexAttribPointer(a, 2, gl.FLOAT, false, 0, 0);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    }
    /** glass: hình nhìn qua kính (đã mờ đều). lum: bản rất mờ, chỉ để xét sáng / tối. */
    setWall(glass, lum) {
      const { gl } = this;
      this.tex.forEach((t) => gl.deleteTexture(t));
      this.tex = [glass, lum].map((src, i) => {
        const t = gl.createTexture();
        gl.activeTexture(gl.TEXTURE0 + i);
        gl.bindTexture(gl.TEXTURE_2D, t);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, src);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.MIRRORED_REPEAT);
        return t;
      });
      this.aspect = glass.width / glass.height;
      this.ready = true;
    }
    /** Số đo theo px màn hình. rects tính từ góc canvas; origin = góc canvas so với góc màn hình; view = khung đặt hình nền (cover). */
    draw(rects, size, origin, view, look) {
      const { gl, canvas, loc } = this;
      const W = Math.max(1, Math.round(size.w * size.dpr)), H = Math.max(1, Math.round(size.h * size.dpr));
      if (canvas.width !== W || canvas.height !== H) { canvas.width = W; canvas.height = H; }
      gl.viewport(0, 0, W, H);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      if (!this.ready) return;
      const ih = Math.max(view.h, view.w / this.aspect);
      gl.uniform2f(loc.uSize, size.w, size.h);
      gl.uniform2f(loc.uOrigin, origin.x, origin.y);
      gl.uniform4f(loc.uCover, view.w / 2, view.h / 2, ih * this.aspect, ih);
      gl.uniform3f(loc.uTint, ...look.tint);
      for (const [k, v] of [['uFill', look.fill], ['uDark', look.dark ? 1 : 0], ['uBend', look.rim ? look.bend : 0], ['uPow', look.bendPow], ['uDisp', look.dispersion], ['uSat', look.saturate], ['uLight', look.light]]) gl.uniform1f(loc[k], v);
      gl.uniform1i(loc.uGlass, 0);
      gl.uniform1i(loc.uLum, 1);
      for (const b of rects) {
        gl.uniform4f(loc.uRect, b.x, b.y, b.w, b.h);
        gl.uniform1f(loc.uR, Math.min(b.r, b.w / 2, b.h / 2));
        gl.uniform1f(loc.uRim, rimFor(look.rim || 10, b.w, b.h)); // tắt bẻ cong vẫn giữ vệt sáng mép mảnh
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      }
    }
    destroy() { this.tex.forEach((t) => this.gl.deleteTexture(t)); this.gl.deleteProgram(this.prog); }
  }

  /* ---------- Bản đồ bẻ cong cho kính CSS (bar, pop) ---------- */
  const maps = new Map(); // nhớ vài bản gần nhất
  function lensMap(w, h, radius, rim, p) {
    const key = [w, h, radius, rim, p.bend, p.bendPow].join();
    if (maps.has(key)) return maps.get(key);
    const r = Math.min(Math.max(radius, rim * 1.25), w / 2, h / 2), N = 128;
    const table = Array.from({ length: N + 1 }, (_, i) => rim * bendAt(1 - i / N, p));
    const max = Math.max(...table);
    const c = document.createElement('canvas');
    c.width = w; c.height = h;
    const ctx = c.getContext('2d');
    if (!ctx || !max) return null;
    const img = ctx.createImageData(w, h);
    for (let y = 0, i = 0; y < h; y++) for (let x = 0; x < w; x++, i += 4) {
      const { d, nx, ny } = roundRect(x + 0.5, y + 0.5, w, h, r);
      const m = d >= 0 ? 1 : -d < rim ? table[Math.round((-d / rim) * N)] / max : 0;
      img.data[i] = 128 - nx * m * 127; // đỏ = lệch ngang, 128 = không lệch
      img.data[i + 1] = 128 - ny * m * 127; // xanh lá = lệch dọc
      img.data[i + 2] = 128;
      img.data[i + 3] = 255;
    }
    ctx.putImageData(img, 0, 0);
    const map = { url: c.toDataURL(), scale: max * 2 };
    if (maps.size > 24) maps.delete(maps.keys().next().value);
    maps.set(key, map);
    return map;
  }
  /** Chỉ trình duyệt nhân Chromium nhận bộ lọc SVG trong backdrop-filter; nơi khác là kính mờ. */
  const lensSupported = () => /Chrome\//.test(navigator.userAgent) && CSS.supports('backdrop-filter', 'url(#a)');

  /* ---------- Xét hình nền: chữ trắng hay đen, kính cần đặc tới đâu ---------- */
  const lin = (v) => { const c = v / 255; return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
  const luminance = (r, g, b) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
  const contrast = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  /** Độ đặc nhỏ nhất (%) để chữ đạt tương phản ratio:1 trên MỌI điểm màu phía sau. */
  function minFill(px, glass, text, ratio = 5.5) {
    const lt = luminance(...text);
    for (let a = 20; a < 95; a += 2) {
      let ok = true;
      for (let i = 0; i < px.length && ok; i += 4) {
        const mix = (k) => (glass[k] * a + px[i + k] * (100 - a)) / 100;
        ok = contrast(lt, luminance(mix(0), mix(1), mix(2))) >= ratio;
      }
      if (ok) return a;
    }
    return 95;
  }

  const loadImage = (url) => new Promise((ok, bad) => {
    const img = new Image();
    if (/^https?:/.test(url)) img.crossOrigin = 'anonymous'; // không có CORS thì WebGL không đọc được ảnh
    img.onload = () => ok(img);
    img.onerror = () => bad(new Error('Không mở được hình nền: ' + url.slice(0, 80)));
    img.src = url;
  });
  function hexRgb(v, d) {
    const m = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec((v || '').trim());
    if (!m) return d;
    const n = parseInt(m[1].length === 3 ? [...m[1]].map((c) => c + c).join('') : m[1], 16);
    return [n >> 16, (n >> 8) & 255, n & 255];
  }
  /** Mức phóng giao diện (html { zoom }). Lấy thẳng từ CSS, đừng chia cho offsetWidth: số đã làm tròn, kính sẽ rung. */
  const uiZoom = () => Number(getComputedStyle(root).zoom) || 1;

  /** Vẽ img (hoặc nền chuyển màu) ra canvas, mờ đều blur px, phủ dim nếu có. */
  function softCanvas(img, sky, max, blur, dim) {
    const iw = img?.naturalWidth || 1600, ih = img?.naturalHeight || 1000;
    const k = Math.min(1, max / Math.max(iw, ih)), w = Math.max(1, Math.round(iw * k)), h = Math.max(1, Math.round(ih * k));
    const make = (a, b) => { const c = document.createElement('canvas'); c.width = a; c.height = b; return [c, c.getContext('2d', { willReadFrequently: max <= 200 })]; };
    const [c, ctx] = make(w, h);
    const fill = (cx, a, b, m) => {
      if (img) return cx.drawImage(img, -m, -m, a + m * 2, b + m * 2);
      const g = cx.createLinearGradient(a * 0.4, 0, a * 0.6, b);
      sky.forEach((v, i) => g.addColorStop([0, 0.46, 1][i], v));
      cx.fillStyle = g;
      cx.fillRect(0, 0, a, b);
    };
    const r = blur * k;
    if (r >= 0.5 && !('filter' in ctx && !softCanvas.noFilter)) {
      // Safari không có ctx.filter: thu nhỏ từng nửa rồi phóng lại cũng ra ảnh mờ mịn
      let [s, sx] = make(w, h);
      fill(sx, w, h, 0);
      for (let f = r; f > 1; f /= 2) { const [n, nx] = make(Math.max(4, s.width >> 1), Math.max(4, s.height >> 1)); nx.drawImage(s, 0, 0, n.width, n.height); s = n; }
      while (s.width * 2 < w) { const [n, nx] = make(s.width * 2, s.height * 2); nx.imageSmoothingQuality = 'high'; nx.drawImage(s, 0, 0, n.width, n.height); s = n; }
      ctx.imageSmoothingQuality = 'high';
      ctx.drawImage(s, 0, 0, w, h);
    } else {
      if (r) ctx.filter = `blur(${r}px)`;
      fill(ctx, w, h, r * 2); // vẽ tràn mép để viền không bị tối
      ctx.filter = 'none';
    }
    if (dim) { ctx.fillStyle = dim; ctx.fillRect(0, 0, w, h); }
    return c;
  }

  /* ---------- Bộ điều khiển ---------- */
  function create(opts = {}) {
    const o = {
      host: document.body, //  khối chứa các ô; trang cuộn trong khối riêng thì đưa khối NỘI DUNG của nó vào đây
      isNight: () => { const t = root.getAttribute('data-theme'); return t === 'dark' || (t !== 'light' && matchMedia('(prefers-color-scheme: dark)').matches); },
      navMedia: '(min-width: 761px)', // hẹp hơn thì nav nằm dưới đáy, đè lên nội dung: dùng kính CSS
      tint: { light: [255, 255, 255], dark: [18, 23, 38] },
      dim: 'rgba(7,11,24,.58)', // phủ lên ảnh chỉ có bản ngày khi giao diện Tối
      spare: 260, //    vẽ dư trên và dưới màn hình, px, để cuộn nhanh không lộ chỗ trống
      maxPixels: 5e6, // trần điểm ảnh, để màn hình 4K không nặng máy
      onChange: null,
      ...opts,
    };
    let prefs = { ...DEFAULTS, ...o.prefs }, wall = {}, img = null, night = o.isNight(), navMin = 60, gone = false, wallNo = 0;
    const offs = [];
    const on = (t, ev, fn, op) => { t.addEventListener(ev, fn, op); offs.push(() => t.removeEventListener(ev, fn, op)); };
    const moving = () => root.hasAttribute('data-lg-moving');
    const wide = matchMedia(o.navMedia);
    const url = () => (night && wall.night) || wall.day || '';
    const dim = () => (night && wall.day && !wall.night ? o.dim : '');
    const sky = () => ['--lg-sky-1', '--lg-sky-2', '--lg-sky-3'].map((v) => getComputedStyle(root).getPropertyValue(v).trim() || '#dde6f4');
    const look = (p) => ({ bend: p.bend, bendPow: p.bendPow, dispersion: p.dispersion, saturate: p.saturate, light: p.light });

    // Mốc màn hình: đặt ngoài mọi khối có transform, nếu không position: fixed sẽ tính theo khối đó
    const probe = Object.assign(document.createElement('i'), { className: 'lg-view', ariaHidden: 'true' });
    const layer = Object.assign(document.createElement('div'), { className: 'lg-layer', ariaHidden: 'true' });
    const cv = layer.appendChild(document.createElement('canvas'));
    const defs = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    defs.setAttribute('class', 'lg-defs'); defs.setAttribute('width', 0); defs.setAttribute('height', 0); defs.setAttribute('aria-hidden', 'true');
    document.body.prepend(probe, defs);
    o.host.classList.add('lg-host');
    o.host.prepend(layer);

    let painter = null;
    const fallback = () => { painter = null; apply(); };
    try { if (o.noWebGL) throw 0; painter = new Painter(cv); on(cv, 'webglcontextlost', fallback); } catch { painter = null; }

    /* --- Ô nội dung: 1 canvas đặt TRONG trang nên mép kính dính vào ô khi cuộn --- */
    let panes = [], stale = true, frame = 0, until = 0;
    const PANE = '[data-glass="pane"]';
    const ro = new ResizeObserver(() => (moving() ? paintNow() : kick()));
    const collect = () => {
      stale = false;
      ro.disconnect();
      ro.observe(o.host);
      panes = [...o.host.querySelectorAll(PANE)]
        .filter((el) => !el.parentElement.closest('[data-glass="pane"], [data-glass="pop"]')) // không chồng kính lên kính
        .map((el) => { ro.observe(el); return { el, r: parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0 }; });
    };
    function paint() {
      frame = 0;
      if (gone || !painter || !prefs.on || prefs.panes !== 'liquid') return;
      if (stale) collect();
      const b = layer.getBoundingClientRect(), v = probe.getBoundingClientRect(), k = uiZoom();
      const size = { w: v.width, h: v.height + o.spare * 2, dpr: 1 };
      size.dpr = Math.min(devicePixelRatio || 1, 2, Math.sqrt(o.maxPixels / (size.w * size.h)));
      const left = v.left, top = v.top - o.spare;
      cv.style.width = `${size.w / k}px`;
      cv.style.height = `${size.h / k}px`;
      cv.style.transform = `translate(${(left - b.left) / k}px, ${(top - b.top) / k}px)`;
      const rects = [];
      for (const { el, r } of panes) {
        const e = el.getBoundingClientRect();
        if (e.width < 4 || e.height < 4 || e.bottom < top || e.top > top + size.h) continue;
        rects.push({ x: e.left - left, y: e.top - top, w: e.width, h: e.height, r: r * k });
      }
      painter.draw(rects, size, { x: left - v.left, y: top - v.top }, { w: v.width, h: v.height }, {
        ...look(prefs), rim: prefs.lens ? prefs.rim * k : 0, dark: night,
        fill: Math.min(0.95, (prefs.fill / 100) * (night ? 1.1 : 1)),
        tint: (night ? o.tint.dark : o.tint.light).map((c) => c / 255),
      });
      if (performance.now() < until || o.host.querySelector('[data-lg-live]')) frame = requestAnimationFrame(paint);
    }
    /** Vẽ lại ở khung hình tới; ms > 0 thì vẽ tiếp trong lúc các ô còn đang chuyển động. */
    function kick(ms = 0) {
      until = Math.max(until, performance.now() + ms);
      if (!frame && !moving()) frame = requestAnimationFrame(paint);
    }
    /** Vẽ ngay trong khung hình này: dùng khi tự dời ô bằng JS. */
    function paintNow() { cancelAnimationFrame(frame); paint(); }

    /* --- Thanh bên: sau lưng chỉ có hình nền đứng yên, vẽ một lần dùng mãi --- */
    const navs = [];
    const navSync = () => {
      for (let i = navs.length - 1; i >= 0; i--) if (!navs[i].el.isConnected) { navs[i].end(); navs.splice(i, 1); }
      for (const el of document.querySelectorAll('[data-glass="nav"]')) {
        if (!painter || navs.some((n) => n.el === el)) continue;
        const c = Object.assign(document.createElement('canvas'), { className: 'lg-nav', ariaHidden: 'true' });
        el.prepend(c);
        try {
          const n = { el, c, p: new Painter(c) };
          c.addEventListener('webglcontextlost', () => el.removeAttribute('data-lg-canvas'));
          const r = new ResizeObserver(() => { if (!moving()) navPaint(n); });
          r.observe(el);
          n.end = () => { r.disconnect(); n.p.destroy(); c.remove(); el.removeAttribute('data-lg-canvas'); };
          navs.push(n);
        } catch { c.remove(); }
      }
    };
    function navPaint({ el, c, p }) {
      const use = prefs.on && painter && p.ready && wide.matches;
      el.toggleAttribute('data-lg-canvas', Boolean(use));
      if (!use) return;
      const b = el.getBoundingClientRect(), v = probe.getBoundingClientRect(), k = uiZoom();
      if (!b.width || !b.height) return;
      const css = getComputedStyle(el), clear = prefs.clear / 100;
      const tint = hexRgb(css.getPropertyValue('--lg-nav-bg'), night ? [10, 17, 32] : [255, 255, 255]);
      const w = Math.max(260 * k, b.width); // rộng dư để lúc thu / mở không phải đổi cỡ canvas
      c.style.width = `${w / k}px`;
      c.style.height = `${b.height / k}px`;
      p.draw([{ x: 0, y: 0, w: b.width, h: b.height, r: (parseFloat(css.borderTopLeftRadius) || 0) * k }],
        { w, h: b.height, dpr: Math.min(devicePixelRatio || 1, 2) }, { x: b.left - v.left, y: b.top - v.top }, { w: v.width, h: v.height },
        { ...look(prefs), rim: prefs.lens ? prefs.rim * k : 0, fill: url() ? Math.max(navMin / 100, 0.88 - 0.6 * clear) : 0.9 - 0.3 * clear, dark: luminance(...tint) < 0.2, tint: tint.map((x) => x / 255) });
    }

    /* --- Thanh nổi và bảng bung ra: kính CSS, thêm bản đồ SVG để bẻ cong --- */
    const lensed = new Map();
    let lensFrame = 0, lensNo = 0;
    const lensRo = new ResizeObserver(() => lensSoon());
    const lensSoon = () => { cancelAnimationFrame(lensFrame); lensFrame = requestAnimationFrame(lensSync); };
    function lensSync() {
      const use = prefs.on && prefs.lens && lensSupported();
      const els = new Set(document.querySelectorAll('[data-glass="bar"], [data-glass="pop"], [data-glass="nav"]:not([data-lg-canvas])'));
      for (const [el, f] of lensed) if (!els.has(el)) { lensRo.unobserve(el); f.node.remove(); el.style.removeProperty('--lg-lens'); lensed.delete(el); }
      for (const el of els) {
        if (!lensed.has(el)) {
          const node = document.createElementNS('http://www.w3.org/2000/svg', 'filter');
          node.id = `lg-lens-${++lensNo}`;
          for (const [a, v] of [['x', 0], ['y', 0], ['width', '100%'], ['height', '100%'], ['color-interpolation-filters', 'sRGB']]) node.setAttribute(a, v);
          defs.append(node);
          lensed.set(el, { node, key: '' });
          lensRo.observe(el);
        }
        const f = lensed.get(el), w = el.offsetWidth, h = el.offsetHeight;
        if (!use || !w || !h || w * h > 900000) { el.style.removeProperty('--lg-lens'); continue; }
        const rim = rimFor(prefs.rim, w, h), map = lensMap(w, h, parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, rim, prefs);
        if (!map) { el.style.removeProperty('--lg-lens'); continue; }
        if (f.key !== map.url) {
          f.key = map.url;
          f.node.innerHTML = `<feImage href="${map.url}" x="0" y="0" width="${w}" height="${h}" preserveAspectRatio="none" result="m"/><feDisplacementMap in="SourceGraphic" in2="m" scale="${map.scale}" xChannelSelector="R" yChannelSelector="G"/>`;
        }
        el.style.setProperty('--lg-lens', `url("#${f.node.id}")`);
      }
    }

    /* --- Hình nền --- */
    async function loadWall() {
      const no = ++wallNo;
      night = o.isNight();
      const u = url();
      let next = null;
      if (u) { try { next = await loadImage(u); } catch (e) { console.warn(e.message); } }
      if (gone || no !== wallNo) return;
      img = next;
      if (img) {
        root.style.setProperty('--lg-wall', `${dim() ? `linear-gradient(${dim()} 0 100%), ` : ''}url("${u}")`);
        root.style.setProperty('--lg-wall-ratio', (img.naturalWidth / img.naturalHeight || 1.6).toFixed(4));
        const ctx = softCanvas(img, null, 160, 0, dim()).getContext('2d', { willReadFrequently: true }), W = ctx.canvas.width, H = ctx.canvas.height;
        try {
          const left = ctx.getImageData(0, 0, Math.ceil(W * 0.28), Math.ceil(H * 0.62)).data; // chỗ nav đứng
          const top = ctx.getImageData(Math.floor(W * 0.1), 0, Math.ceil(W * 0.9), Math.ceil(H * 0.24)).data; // chỗ tiêu đề đứng
          const light = minFill(left, [255, 255, 255], [13, 21, 34]), dark = minFill(left, [10, 17, 32], [255, 255, 255]);
          let sum = 0, hard = 0;
          for (let i = 0; i < top.length; i += 4) sum += 0.2126 * top[i] + 0.7152 * top[i + 1] + 0.0722 * top[i + 2];
          const tone = sum / (top.length / 4) / 255 < 0.5 ? 'dark' : 'light', ink = tone === 'dark' ? 1 : luminance(16, 24, 38);
          for (let i = 0; i < top.length; i += 4) if (contrast(luminance(top[i], top[i + 1], top[i + 2]), ink) < 4) hard++;
          const navDark = night || dark < light; // giao diện Tối thì nav luôn là kính tối
          navMin = navDark ? dark : light;
          root.setAttribute('data-lg-wall', tone);
          root.setAttribute('data-lg-nav', navDark ? 'dark' : 'light');
          root.toggleAttribute('data-lg-busy', hard > top.length / 4 / 50);
          root.style.setProperty('--lg-nav-min', `${navMin}%`);
        } catch { // ảnh khác tên miền, không có CORS
          img = null;
          console.warn('Hình nền không cho đọc điểm ảnh (thiếu CORS). Tải ảnh về cùng tên miền.');
        }
      }
      if (!img) { for (const a of ['data-lg-wall', 'data-lg-busy', 'data-lg-nav']) root.removeAttribute(a); root.style.removeProperty('--lg-wall'); }
      textures();
    }
    function textures() {
      if (!painter) return lensSoon();
      const pair = (soft) => [
        softCanvas(img, sky(), soft ? clamp(5000 / soft, 400, 2048) : 2048, prefs.wallBlur + soft, dim()), // càng mờ càng cần ít điểm ảnh
        softCanvas(img, sky(), 200, prefs.wallBlur + 26, dim()),
      ];
      painter.setWall(...pair(prefs.blur));
      if (navs.length) { const c = pair(20 - 18 * (prefs.clear / 100)); for (const n of navs) { n.p.setWall(...c); navPaint(n); } }
      lensSoon();
      kick(300);
    }
    function apply() {
      root.toggleAttribute('data-lg', prefs.on);
      root.setAttribute('data-lg-panes', prefs.panes === 'solid' ? 'solid' : painter ? 'liquid' : 'css');
      for (const [k, v] of [['--lg-clear', prefs.clear / 100], ['--lg-pane-blur', `${prefs.blur}px`], ['--lg-pane-fill', `${prefs.fill}%`], ['--lg-solid', `${100 - prefs.solid}%`], ['--lg-wall-blur', `${prefs.wallBlur}px`], ['--lg-light', prefs.light]]) root.style.setProperty(k, v);
      stale = true;
      for (const n of navs) navPaint(n);
      lensSoon();
      kick(300);
      o.onChange?.({ ...prefs });
    }

    /* --- Theo dõi trang --- */
    const mo = new MutationObserver((list) => {
      const real = list.filter((m) => !layer.contains(m.target) && !defs.contains(m.target) && !m.target.classList?.contains('lg-nav'));
      if (!real.length) return;
      if (real.some((m) => m.type === 'childList')) {
        stale = true;
        const n = navs.length;
        navSync();
        if (navs.length !== n) textures();
        lensSoon();
      }
      kick(real.some((m) => m.type === 'attributes') ? 320 : 0);
    });
    mo.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['class', 'style', 'open', 'hidden'] });
    const theme = new MutationObserver(() => void loadWall());
    theme.observe(root, { attributes: true, attributeFilter: ['data-theme', 'data-palette'] });
    on(matchMedia('(prefers-color-scheme: dark)'), 'change', () => void loadWall());
    on(window, 'scroll', () => kick(), { passive: true, capture: true });
    on(window, 'resize', () => { kick(); requestAnimationFrame(() => navs.forEach(navPaint)); });
    on(wide, 'change', () => { navs.forEach(navPaint); lensSoon(); });
    // Bấm vào kính thì sáng lên từ đầu ngón tay
    let lit = null;
    const dark = () => lit?.removeAttribute('data-lg-lit');
    on(window, 'pointerdown', (e) => {
      lit = e.target.closest?.('[data-glass="bar"], [data-glass="nav"]');
      if (!lit) return;
      const b = lit.getBoundingClientRect(), k = uiZoom();
      lit.style.setProperty('--lg-mx', `${(e.clientX - b.left) / k}px`);
      lit.style.setProperty('--lg-my', `${(e.clientY - b.top) / k}px`);
      lit.setAttribute('data-lg-lit', '');
    });
    on(window, 'pointerup', dark);
    on(window, 'pointercancel', dark);

    navSync();
    apply();
    void loadWall();

    return {
      get prefs() { return { ...prefs }; },
      get engine() { return painter ? 'webgl' : 'css'; },
      set(p) {
        const old = prefs;
        prefs = { ...prefs, ...p };
        apply();
        if (old.blur !== prefs.blur || old.clear !== prefs.clear || old.wallBlur !== prefs.wallBlur) textures();
      },
      /** { day, night }: đường dẫn ảnh. Chỉ có day thì giao diện Tối tự phủ tối. {} = nền chuyển màu --lg-sky-*. */
      setWallpaper(w) { wall = w || {}; return loadWall(); },
      kick,
      /** Gọi ngay sau khi tự dời ô / đổi bề ngang nav bằng JS, trong cùng khung hình. */
      frame() { paintNow(); navs.forEach(navPaint); },
      destroy() {
        gone = true;
        cancelAnimationFrame(frame); cancelAnimationFrame(lensFrame);
        ro.disconnect(); lensRo.disconnect(); mo.disconnect(); theme.disconnect();
        offs.forEach((f) => f());
        navs.forEach((n) => n.end());
        for (const el of lensed.keys()) el.style.removeProperty('--lg-lens');
        painter?.destroy();
        layer.remove(); probe.remove(); defs.remove();
        o.host.classList.remove('lg-host');
        for (const a of ['data-lg', 'data-lg-panes', 'data-lg-wall', 'data-lg-nav', 'data-lg-busy']) root.removeAttribute(a);
      },
    };
  }

  /* ---------- Thu / mở thanh bên, không rung ---------- */
  /** Lò xo tắt dần, không nảy: bắt đầu từ từ, đi nhanh rồi êm dần. 0 -> 1. */
  function glide(t) {
    const f = (x) => 1 - (1 + 8.5 * x) * Math.exp(-8.5 * x);
    return t >= 1 ? 1 : t <= 0 ? 0 : f(t) / f(1);
  }
  let stopSlide = null;
  /**
   * nav và main nằm cạnh nhau trong một khối flex. change() đổi trạng thái (thêm / bỏ class...).
   * Trang dàn lại đúng 1 lần theo cỡ cuối; nội dung trượt bằng transform, nav bù lề đúng phần chênh.
   * Dời tới đâu vẽ kính tới đó trong cùng khung hình. Đừng giao cho CSS transition / WAAPI:
   * chúng chạy nhịp riêng của card đồ họa, kính vẽ bằng canvas sẽ lệch với ô và rung.
   */
  function slide({ nav, main, change, glass, ms = 340, bars = '[data-glass="bar"]' }) {
    stopSlide?.();
    const k = uiZoom(), start = nav.getBoundingClientRect().width / k;
    change();
    const width = nav.getBoundingClientRect().width / k;
    if (Math.abs(start - width) < 2 || matchMedia('(prefers-reduced-motion: reduce)').matches) return glass?.frame();
    // Không đặt transform thẳng lên main: nó gom cả khối vào một lớp, thanh nổi sẽ chui xuống dưới lớp phủ mép trên
    const split = (el) => [...el.children].filter((c) => !c.classList.contains('lg-layer')).flatMap((c) => (!c.matches(bars) && c.querySelector(bars) ? split(c) : [c]));
    const margin = parseFloat(getComputedStyle(nav).marginRight) || 0, mainWidth = getComputedStyle(main).width;
    const parts = split(main), px = 1 / ((devicePixelRatio || 1) * k);
    const put = (t) => {
      const w = Math.round((start + (width - start) * glide(t)) / px) * px; // chẵn điểm ảnh thật
      nav.style.width = `${w}px`;
      nav.style.marginRight = `${margin + width - w}px`;
      for (const el of parts) el.style.transform = `translateX(${w - width}px)`;
      glass?.frame();
    };
    let raf = 0, t0 = 0;
    root.setAttribute('data-lg-moving', '');
    main.style.flex = 'none';
    main.style.width = mainWidth;
    const done = () => {
      stopSlide = null;
      cancelAnimationFrame(raf);
      root.removeAttribute('data-lg-moving');
      for (const p of ['width', 'margin-right']) nav.style.removeProperty(p);
      for (const p of ['flex', 'width']) main.style.removeProperty(p);
      for (const el of parts) el.style.removeProperty('transform');
      glass?.frame();
    };
    const step = (now) => {
      t0 ||= now;
      const t = (now - t0) / ms;
      if (t >= 1) return done();
      put(t);
      raf = requestAnimationFrame(step);
    };
    stopSlide = done;
    put(0);
    raf = requestAnimationFrame(step);
  }

  globalThis.LiquidGlass = { ...globalThis.LiquidGlass, create, slide, glide, DEFAULTS, PRESETS, minFill, contrast, luminance, bendAt, rimFor, roundRect, lensSupported, softCanvas };
})();
