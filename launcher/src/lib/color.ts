function luminance(hex: string): number | null {
  let h = hex.replace(/^#/, "");
  if (h.length === 3) h = [...h].map((c) => c + c).join("");
  if (!/^[0-9a-fA-F]{6}$/.test(h)) return null;
  const [r, g, b] = [0, 2, 4].map((i) => {
    const c = parseInt(h.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

// Text colour for a button filled with the admin's accent (launcher.toml): whichever of white or near-black contrasts more.
export function onAccent(accent: string): string {
  const l = luminance(accent);
  if (l === null) return "#ffffff";
  const white = 1.05 / (l + 0.05);
  const dark = (l + 0.05) / (0.0137 + 0.05);
  return white >= dark ? "#ffffff" : "#111418";
}
