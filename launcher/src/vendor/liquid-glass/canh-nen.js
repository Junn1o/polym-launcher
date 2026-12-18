/*
 * Bốn cảnh nền vẽ bằng SVG, mỗi cảnh có bản ngày và bản đêm cùng đường nét. Không cần tải ảnh.
 * Nạp sau liquid-glass.js:  glass.setWallpaper(LiquidGlass.scene('nui'))
 */
(() => {
  /** Số giả ngẫu nhiên cố định theo hạt giống, để cảnh lần nào cũng như nhau. */
  function rng(seed) {
    let s = seed;
    return () => { s = (s * 16807) % 2147483647; return s / 2147483647; };
  }
  const W = 1600, H = 1000;
  const svg = (defs, body) =>
    `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid slice"><defs>${defs}</defs>${body}</svg>`;
  const grad = (id, stops) =>
    `<linearGradient id="${id}" x1="0" y1="0" x2="0" y2="1">${stops.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('')}</linearGradient>`;

  /** Dải đồi: đường cong ghép từ vài sóng. */
  function ridge(y, amp, freq, phase, rough = 0, seed = 7) {
    const r = rng(seed);
    let d = `M0 ${H}`;
    for (let x = 0; x <= W; x += 20) {
      const v = y + Math.sin(x * freq + phase) * amp + Math.sin(x * freq * 2.3 + phase * 1.7) * amp * 0.45 + (r() - 0.5) * rough;
      d += `L${x} ${v.toFixed(1)}`;
    }
    return `${d}L${W} ${H}Z`;
  }

  /** Bầu trời sao, thưa dần về phía chân trời. */
  function stars(n, bottom, seed) {
    const r = rng(seed);
    let out = '';
    for (let i = 0; i < n; i++) {
      const y = r() ** 1.5 * bottom;
      out += `<circle cx="${(r() * W).toFixed(0)}" cy="${y.toFixed(0)}" r="${(0.8 + r() * 1.5).toFixed(1)}" fill="#e9efff" opacity="${((0.35 + r() * 0.6) * (1 - (y / bottom) * 0.6)).toFixed(2)}"/>`;
    }
    return out;
  }
  const HALO = '<radialGradient id="h"><stop offset="0" stop-color="#dfe8ff" stop-opacity=".38"/><stop offset=".35" stop-color="#b9c9f5" stop-opacity=".13"/><stop offset="1" stop-color="#b9c9f5" stop-opacity="0"/></radialGradient>';
  const moon = (x, y, s) => `<circle cx="${x}" cy="${y}" r="${s * 5}" fill="url(#h)"/><circle cx="${x}" cy="${y}" r="${s}" fill="#f1efe0"/><circle cx="${x - s * 0.28}" cy="${y - s * 0.2}" r="${s * 0.2}" fill="#dcdacb"/><circle cx="${x + s * 0.3}" cy="${y + s * 0.26}" r="${s * 0.27}" fill="#e0decf"/>`;

  // Mỗi cảnh có bản ngày và bản đêm (dùng khi giao diện Tối), cùng đường nét, khác ánh sáng.
  const SCENES = {
    // Bình minh trên núi / trăng lên trên núi
    nui(night) {
      const cols = night ? ['#33406f', '#2b3661', '#242d53', '#1b2344', '#131a35', '#0b1126'] : ['#f0a98a', '#d98283', '#a9637c', '#6c4a6d', '#3d3858', '#1f2744'];
      const hills = cols.map((c, i) => `<path fill="${c}" d="${ridge(470 + i * 92, 62 - i * 5, 0.0042 + i * 0.0009, i * 1.9 + 0.6, 12 - i, 11 + i)}"/>`).join('');
      if (night) return svg(HALO + grad('s', [[0, '#080d20'], [0.3, '#131c40'], [0.52, '#34406f'], [0.64, '#5a5484']]), `<rect width="${W}" height="${H}" fill="url(#s)"/>${stars(170, 430, 23)}${moon(1090, 300, 48)}${hills}`);
      return svg(grad('s', [[0, '#5f8fc4'], [0.32, '#a9c4dd'], [0.52, '#fbd9b0'], [0.66, '#f8b48c']]), `<rect width="${W}" height="${H}" fill="url(#s)"/><circle cx="1090" cy="395" r="78" fill="#fff3d6"/>${hills}`);
    },
    // Ruộng bậc thang / mùa nước đổ dưới trăng
    ruong(night) {
      const tones = night ? ['#2f5266', '#1d4044', '#173a38', '#27495c', '#12302f', '#0f2a2c', '#375c70', '#18393a'] : ['#e7d774', '#c6cf58', '#93b844', '#5f9c3f', '#3d8043', '#2a6645', '#dfe7a0', '#78ab44'];
      let body = `<rect width="${W}" height="${H}" fill="url(#s)"/>${night ? stars(130, 260, 31) + moon(1180, 130, 36) : ''}<path fill="${night ? '#1d3247' : '#8fb7b0'}" d="${ridge(250, 46, 0.005, 1)}"/><path fill="${night ? '#16293a' : '#5d948a'}" d="${ridge(310, 40, 0.006, 3)}"/>`;
      for (let i = 0; i < 17; i++) {
        const p = ridge(370 + i * 39 + i * i * 0.5, 44 + i * 1.5, 0.0046, 0.6 + i * 0.16);
        body += `<path fill="${tones[(i * 3) % tones.length]}" stroke="${night ? '#86aebb' : '#f7f3c8'}" stroke-width="${night ? 2 : 4}"${night ? ` stroke-opacity="${(0.55 - i * 0.022).toFixed(2)}"` : ''} d="${p}"/>`;
      }
      return svg(night ? HALO + grad('s', [[0, '#070e1e'], [0.4, '#1f3a55']]) : grad('s', [[0, '#bfe0ee'], [0.4, '#f4f3da']]), body);
    },
    // Biển và cánh buồm / biển đêm, thuyền lên đèn
    bien(night) {
      const c = night ? ['#1c4560', '#173b55', '#12324a', '#0f2a40', '#0c2236', '#091b2d', '#061424'] : ['#4fc3cf', '#33aebf', '#1f97ae', '#14809b', '#0f6a87', '#0b5573', '#08425e'];
      const lamp = '<circle cx="84" cy="2" r="34" fill="#ffcf7a" opacity=".2"/><circle cx="84" cy="2" r="6" fill="#ffdf9e"/>';
      const sail = (x, y, s, col) => `<g transform="translate(${x} ${y}) scale(${s})"><path d="M0 -120L0 0L78 0Z" fill="${col}"/><path d="M-8 -96L-8 0L-52 0Z" fill="${night ? '#8d97ad' : '#fff8ea'}"/><path d="M-62 10L92 10L70 34L-42 34Z" fill="${night ? '#1d1520' : '#5a2f25'}"/>${night ? lamp : ''}</g>`;
      const red = night ? '#8a4a4c' : '#f26a4b', gold = night ? '#94794c' : '#f5b83d';
      let body = `<rect width="${W}" height="${H}" fill="url(#s)"/>${night ? stars(190, 420, 53) + moon(1330, 170, 46) : '<circle cx="360" cy="230" r="70" fill="#fffbe6"/>'}`;
      const r = rng(61);
      c.forEach((col, i) => {
        body += `<path fill="${col}" stroke="${night ? '#9cc6dc' : '#d9f6f4'}" stroke-opacity="${night ? (0.4 - i * 0.045).toFixed(2) : 0.75 - i * 0.08}" stroke-width="${night ? 3 : 5}" d="${ridge(440 + i * 82, 13 + i * 4, 0.011 - i * 0.0009, i * 2.2)}"/>`;
        // Vệt trăng trên mặt nước
        if (night) for (let k = 0; k < 5; k++) { const w = 26 + r() * (46 + i * 14); body += `<rect x="${(1330 - w / 2 + (r() - 0.5) * (40 + i * 18)).toFixed(0)}" y="${(466 + i * 82 + k * 13).toFixed(0)}" width="${w.toFixed(0)}" height="3" rx="1.5" fill="#e6ecf8" opacity="${(0.42 - i * 0.045).toFixed(2)}"/>`; }
        if (i === 0) body += sail(1130, 430, 1, red) + sail(560, 440, 0.55, gold);
        if (i === 2) body += sail(820, 640, 1.5, gold);
      });
      return svg(night ? HALO + grad('s', [[0, '#060b1c'], [0.45, '#23476a']]) : grad('s', [[0, '#8fd3ee'], [0.45, '#e8f8f4']]), body);
    },
    // Trên mây, nhìn từ máy bay (ngày / đêm)
    bay(night) {
      const r = rng(41);
      const cols = night ? ['#2b3a62', '#263458', '#212d4e', '#1b2644', '#161f3a', '#111930'] : ['#bcd6f2', '#cfe1f6', '#dfebf9', '#ebf3fc', '#f5f9fe', '#ffffff'];
      let body = `<rect width="${W}" height="${H}" fill="url(#s)"/>${night ? stars(230, 470, 67) + moon(1180, 170, 44) : ''}`;
      for (let row = 0; row < 6; row++) {
        const y = 470 + row * 100, col = cols[row];
        for (let x = -60; x < W + 80; x += 75 + r() * 60) body += `<circle cx="${x.toFixed(0)}" cy="${(y + (r() - 0.5) * 50).toFixed(0)}" r="${(58 + r() * 52).toFixed(0)}" fill="${col}"/>`;
        body += `<rect x="0" y="${y + 30}" width="${W}" height="${H}" fill="${col}"/>`;
      }
      const wing = night ? ['#55648a', '#2c3757', '#8c3b41'] : ['#f4f7fb', '#9db4cf', '#e2483d'];
      body += `<path d="M1600 560L1010 430Q985 424 1000 440L1600 700Z" fill="${wing[0]}"/><path d="M1600 640L1000 440L1600 700Z" fill="${wing[1]}"/><path d="M1012 432L996 352L1034 436Z" fill="${wing[2]}"/>`;
      if (night) body += '<circle cx="1000" cy="436" r="40" fill="#ff6b5e" opacity=".22"/><circle cx="1000" cy="436" r="6" fill="#ffb0a6"/>';
      return svg(night ? HALO + grad('s', [[0, '#050a1a'], [0.35, '#111c3f'], [0.6, '#33457a']]) : grad('s', [[0, '#1c5fb5'], [0.35, '#4d95dc'], [0.6, '#a8d0f2']]), body);
    },
  };

  const urls = {};
  const blob = (id, night) => (urls[id + night] ??= URL.createObjectURL(new Blob([SCENES[id](night)], { type: 'image/svg+xml' })));
  const SCENE_LABELS = { nui: 'Bình minh', ruong: 'Ruộng bậc thang', bien: 'Biển', bay: 'Trên mây' };
  /** { day, night } để đưa thẳng vào setWallpaper. */
  const scene = (id) => ({ day: blob(id, false), night: blob(id, true) });
  globalThis.LiquidGlass = { ...globalThis.LiquidGlass, scene, SCENE_LABELS };
})();
