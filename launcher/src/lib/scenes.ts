// App-drawn wallpapers next to the kit's own scenes (the vendor kit stays untouched).
const W = 1600;
const H = 900;
const HORIZON = 560;

function palm(x: number, flip: boolean, color: string): string {
  const s = flip ? -1 : 1;
  const trunk = `M${x} ${H} C${x + s * 30} 760 ${x + s * 10} 640 ${x + s * 70} 470`;
  const top = [x + s * 70, 470];
  const leaves = [
    [-170, 40],
    [-120, -40],
    [-30, -90],
    [80, -70],
    [170, 10],
    [120, 70],
  ]
    .map(([dx, dy]) => {
      const ex = top[0] + s * dx;
      const ey = top[1] + dy + 60;
      const cx = top[0] + (s * dx) / 2;
      const cy = top[1] + dy - 30;
      return `<path d="M${top[0]} ${top[1]} Q${cx} ${cy} ${ex} ${ey} Q${cx} ${cy + 26} ${top[0]} ${top[1] + 6}Z" fill="${color}"/>`;
    })
    .join("");
  return `<path d="${trunk}" stroke="${color}" stroke-width="16" fill="none" stroke-linecap="round"/>${leaves}`;
}

function neon(night: boolean): string {
  const sky = night ? ["#07031f", "#2a0b52", "#8a1c7c", "#ff3d8b"] : ["#5b3fd1", "#c64fb7", "#ff7e8a", "#ffc46b"];
  const sea = night ? ["#1a0638", "#05010f"] : ["#4b2280", "#1f0b3d"];
  const sun = night ? ["#ffd36b", "#ff2f8f"] : ["#fff3a6", "#ff5c8a"];
  const grid = night ? "#2ff3ff" : "#ff9be0";
  const ink = night ? "#0b0220" : "#2a0d47";
  let body = `<rect width="${W}" height="${HORIZON}" fill="url(#sky)"/>`;
  if (night) {
    for (let i = 0; i < 90; i++) {
      const x = (i * 337) % W;
      const y = (i * 151) % (HORIZON - 160);
      body += `<circle cx="${x}" cy="${y}" r="${(i % 3) * 0.6 + 0.8}" fill="#fff" opacity="${0.35 + (i % 4) * 0.15}"/>`;
    }
  }
  // Sun with the classic cut stripes towards the horizon.
  body += `<g mask="url(#bands)"><circle cx="800" cy="${HORIZON - 40}" r="230" fill="url(#sun)"/></g>`;
  body += `<rect y="${HORIZON}" width="${W}" height="${H - HORIZON}" fill="url(#sea)"/>`;
  for (let i = 1; i <= 9; i++) {
    const y = HORIZON + (H - HORIZON) * (i / 9) ** 1.8;
    body += `<line x1="0" y1="${y}" x2="${W}" y2="${y}" stroke="${grid}" stroke-opacity="${0.15 + i * 0.05}" stroke-width="2"/>`;
  }
  for (let i = -12; i <= 12; i++) {
    body += `<line x1="${800 + i * 30}" y1="${HORIZON}" x2="${800 + i * 260}" y2="${H}" stroke="${grid}" stroke-opacity="0.35" stroke-width="2"/>`;
  }
  body += `<rect y="${HORIZON - 3}" width="${W}" height="6" fill="${grid}" opacity="0.55"/>`;
  body += palm(150, false, ink) + palm(1460, true, ink) + palm(330, false, ink).replace(/stroke-width="16"/, 'stroke-width="12"');
  let bands = "";
  for (let i = 0; i < 6; i++) bands += `<rect x="0" y="${HORIZON - 150 + i * 26}" width="${W}" height="${4 + i * 2.5}" fill="#000"/>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid slice">
<defs>
<linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">${sky.map((c, i) => `<stop offset="${i / (sky.length - 1)}" stop-color="${c}"/>`).join("")}</linearGradient>
<linearGradient id="sea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${sea[0]}"/><stop offset="1" stop-color="${sea[1]}"/></linearGradient>
<linearGradient id="sun" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${sun[0]}"/><stop offset="1" stop-color="${sun[1]}"/></linearGradient>
<mask id="bands"><rect width="${W}" height="${H}" fill="#fff"/>${bands}<rect y="${HORIZON}" width="${W}" height="${H}" fill="#000"/></mask>
</defs>${body}</svg>`;
}

const EXTRA: Record<string, { label: string; draw: (night: boolean) => string }> = {
  neon: { label: "Hoàng hôn neon", draw: neon },
};

const urls = new Map<string, string>();
const blob = (id: string, night: boolean) => {
  const key = `${id}:${night}`;
  if (!urls.has(key)) urls.set(key, URL.createObjectURL(new Blob([EXTRA[id].draw(night)], { type: "image/svg+xml" })));
  return urls.get(key)!;
};

export const sceneLabels = (): Record<string, string> => ({
  ...LiquidGlass.SCENE_LABELS,
  ...Object.fromEntries(Object.entries(EXTRA).map(([id, s]) => [id, s.label])),
});

export const sceneUrls = (id: string): Wallpaper =>
  id in EXTRA ? { day: blob(id, false), night: blob(id, true) } : LiquidGlass.scene(id);
