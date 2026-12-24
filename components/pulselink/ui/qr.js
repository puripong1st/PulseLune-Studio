// Compact zero-dependency ISO/IEC 18004 QR Code SVG generator (Byte mode, EC Level M, V1-V6).
// Runs 100% locally in-browser with zero CDN or network calls.
window.PulseQR = (() => {
  // GF(256) with primitive polynomial 0x11d (285).
  const EXP = new Uint8Array(512), LOG = new Uint8Array(256);
  for (let x = 1, i = 0; i < 255; i++) {
    EXP[i] = x; LOG[x] = i;
    x <<= 1; if (x & 0x100) x ^= 0x11d;
  }
  for (let i = 255; i < 512; i++) EXP[i] = EXP[i - 255];
  const gfMul = (a, b) => (a && b ? EXP[LOG[a] + LOG[b]] : 0);

  function rsGenPoly(ecLen) {
    let p = [1];
    for (let i = 0; i < ecLen; i++) {
      const next = new Array(p.length + 1).fill(0);
      for (let j = 0; j < p.length; j++) {
        next[j] ^= p[j];
        next[j + 1] ^= gfMul(p[j], EXP[i]);
      }
      p = next;
    }
    return p;
  }

  function rsCompute(data, ecLen) {
    const gen = rsGenPoly(ecLen);
    const rem = new Uint8Array(ecLen);
    for (let i = 0; i < data.length; i++) {
      const factor = data[i] ^ rem[0];
      rem.copyWithin(0, 1);
      rem[ecLen - 1] = 0;
      if (factor) {
        for (let j = 0; j < ecLen; j++) rem[j] ^= gfMul(gen[j + 1], factor);
      }
    }
    return rem;
  }

  // [version, dataCodewords, ecPerBlock, numBlocks, alignmentCenters] for EC level M.
  const VERSIONS = [
    null,
    [1, 16, 10, 1, []],
    [2, 28, 16, 1, [6, 18]],
    [3, 44, 26, 1, [6, 22]],
    [4, 64, 18, 2, [6, 26]],
    [5, 86, 24, 2, [6, 30]],
    [6, 108, 16, 4, [6, 34]],
  ];

  function encodeBytes(text) {
    const utf8 = new TextEncoder().encode(text);
    const spec = VERSIONS.slice(1).find(v => utf8.length <= v[1] - 2);
    if (!spec) throw Error("QR payload too long (max 106 bytes)");
    const [ver, totalData, ecLen, blocks, align] = spec;

    // Bit buffer: 4-bit mode (0100), 8-bit length (V1-V9 byte mode), data, terminator, pad bytes.
    const bits = [];
    const push = (val, n) => { for (let i = n - 1; i >= 0; i--) bits.push((val >> i) & 1); };
    push(0b0100, 4);
    push(utf8.length, 8);
    for (const b of utf8) push(b, 8);
    const maxBits = totalData * 8;
    push(0, Math.min(4, maxBits - bits.length));
    while (bits.length & 7) bits.push(0);
    const data = [];
    for (let i = 0; i < bits.length; i += 8) {
      let byte = 0;
      for (let j = 0; j < 8; j++) byte = (byte << 1) | bits[i + j];
      data.push(byte);
    }
    const pads = [0xec, 0x11];
    for (let p = 0; data.length < totalData; p++) data.push(pads[p & 1]);

    // Split into blocks & compute RS EC, then interleave.
    const blkSize = Math.floor(totalData / blocks);
    const dBlocks = [], eBlocks = [];
    for (let b = 0; b < blocks; b++) {
      const slice = Uint8Array.from(data.slice(b * blkSize, (b + 1) * blkSize));
      dBlocks.push(slice);
      eBlocks.push(rsCompute(slice, ecLen));
    }
    const out = [];
    for (let i = 0; i < blkSize; i++) for (let b = 0; b < blocks; b++) out.push(dBlocks[b][i]);
    for (let i = 0; i < ecLen; i++) for (let b = 0; b < blocks; b++) out.push(eBlocks[b][i]);
    return { ver, align, codewords: out };
  }

  function makeMatrix(ver, align) {
    const n = ver * 4 + 17;
    const m = Array.from({ length: n }, () => new Int8Array(n).fill(-1)); // -1 empty, 0 white, 1 black
    const fn = Array.from({ length: n }, () => new Uint8Array(n)); // 1 if function module

    const setFn = (r, c, v) => {
      if (r >= 0 && r < n && c >= 0 && c < n) { m[r][c] = v ? 1 : 0; fn[r][c] = 1; }
    };

    const drawFinder = (r0, c0) => {
      for (let dr = -1; dr <= 7; dr++) {
        for (let dc = -1; dc <= 7; dc++) {
          const inOuter = dr >= 0 && dr <= 6 && dc >= 0 && dc <= 6;
          const border = dr === 0 || dr === 6 || dc === 0 || dc === 6;
          const center = dr >= 2 && dr <= 4 && dc >= 2 && dc <= 4;
          setFn(r0 + dr, c0 + dc, inOuter && (border || center));
        }
      }
    };
    drawFinder(0, 0);
    drawFinder(0, n - 7);
    drawFinder(n - 7, 0);

    for (let i = 8; i < n - 8; i++) {
      setFn(6, i, (i & 1) === 0);
      setFn(i, 6, (i & 1) === 0);
    }
    setFn(4 * ver + 9, 8, 1); // dark module

    for (const r of align) {
      for (const c of align) {
        if (fn[r][c]) continue;
        for (let dr = -2; dr <= 2; dr++) {
          for (let dc = -2; dc <= 2; dc++) {
            const on = Math.abs(dr) === 2 || Math.abs(dc) === 2 || (dr === 0 && dc === 0);
            setFn(r + dr, c + dc, on);
          }
        }
      }
    }

    // Reserve format information strips.
    for (let i = 0; i <= 8; i++) {
      if (!fn[8][i]) setFn(8, i, 0);
      if (!fn[i][8]) setFn(i, 8, 0);
    }
    for (let i = 0; i < 8; i++) {
      if (!fn[8][n - 1 - i]) setFn(8, n - 1 - i, 0);
    }
    for (let i = 0; i < 7; i++) {
      if (!fn[n - 1 - i][8]) setFn(n - 1 - i, 8, 0);
    }
    return { n, m, fn };
  }

  function formatBits(mask) {
    // EC level M = 00; format = (ec << 3) | mask.
    const data = (0b00 << 3) | mask;
    let rem = data << 10;
    for (let i = 14; i >= 10; i--) {
      if ((rem >> i) & 1) rem ^= 0x537 << (i - 10);
    }
    return ((data << 10) | rem) ^ 0x5412;
  }

  function applyFormat(n, m, mask) {
    const bits = formatBits(mask);
    const bit = i => (bits >> i) & 1;
    for (let i = 0; i <= 5; i++) m[8][i] = bit(14 - i);
    m[8][7] = bit(8);
    m[8][8] = bit(7);
    m[7][8] = bit(6);
    for (let i = 0; i <= 5; i++) m[5 - i][8] = bit(5 - i);
    for (let i = 0; i <= 6; i++) m[n - 1 - i][8] = bit(14 - i);
    for (let i = 0; i <= 7; i++) m[8][n - 8 + i] = bit(7 - i);
  }

  const MASKS = [
    (r, c) => (r + c) % 2 === 0,
    (r, _) => r % 2 === 0,
    (_, c) => c % 3 === 0,
    (r, c) => (r + c) % 3 === 0,
    (r, c) => (Math.floor(r / 2) + Math.floor(c / 3)) % 2 === 0,
    (r, c) => ((r * c) % 2) + ((r * c) % 3) === 0,
    (r, c) => (((r * c) % 2) + ((r * c) % 3)) % 2 === 0,
    (r, c) => (((r + c) % 2) + ((r * c) % 3)) % 2 === 0,
  ];

  function penalty(n, m) {
    let p = 0;
    // Rule 1: runs of 5+
    for (let r = 0; r < n; r++) {
      let runR = 1, runC = 1;
      for (let i = 1; i < n; i++) {
        if (m[r][i] === m[r][i - 1]) { runR++; if (runR === 5) p += 3; else if (runR > 5) p++; } else runR = 1;
        if (m[i][r] === m[i - 1][r]) { runC++; if (runC === 5) p += 3; else if (runC > 5) p++; } else runC = 1;
      }
    }
    // Rule 2: 2x2 blocks
    for (let r = 0; r < n - 1; r++) {
      for (let c = 0; c < n - 1; c++) {
        const v = m[r][c];
        if (v === m[r][c + 1] && v === m[r + 1][c] && v === m[r + 1][c + 1]) p += 3;
      }
    }
    // Rule 3: finder-like pattern 1:1:3:1:1 preceded or followed by 4 light modules
    const PAT_A = [1, 0, 1, 1, 1, 0, 1, 0, 0, 0, 0];
    const PAT_B = [0, 0, 0, 0, 1, 0, 1, 1, 1, 0, 1];
    for (let r = 0; r < n; r++) {
      for (let c = 0; c <= n - 11; c++) {
        let aR = true, bR = true, aC = true, bC = true;
        for (let k = 0; k < 11; k++) {
          if (m[r][c + k] !== PAT_A[k]) aR = false;
          if (m[r][c + k] !== PAT_B[k]) bR = false;
          if (m[c + k][r] !== PAT_A[k]) aC = false;
          if (m[c + k][r] !== PAT_B[k]) bC = false;
        }
        if (aR || bR) p += 40;
        if (aC || bC) p += 40;
      }
    }
    // Rule 4: dark/light balance
    let dark = 0;
    for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (m[r][c]) dark++;
    const pct = (dark * 100) / (n * n);
    p += Math.floor(Math.abs(pct - 50) / 5) * 10;
    return p;
  }

  function buildMatrix(text) {
    const { ver, align, codewords } = encodeBytes(text);
    const bits = [];
    for (const cw of codewords) for (let i = 7; i >= 0; i--) bits.push((cw >> i) & 1);

    let best = null, bestScore = Infinity;
    for (let maskIdx = 0; maskIdx < 8; maskIdx++) {
      const { n, m, fn } = makeMatrix(ver, align);
      let bi = 0, up = true;
      for (let col = n - 1; col > 0; col -= 2) {
        if (col === 6) col--;
        for (let step = 0; step < n; step++) {
          const r = up ? n - 1 - step : step;
          for (let dx = 0; dx < 2; dx++) {
            const c = col - dx;
            if (fn[r][c]) continue;
            const raw = bi < bits.length ? bits[bi++] : 0;
            m[r][c] = MASKS[maskIdx](r, c) ? raw ^ 1 : raw;
          }
        }
        up = !up;
      }
      applyFormat(n, m, maskIdx);
      const score = penalty(n, m);
      if (score < bestScore) { bestScore = score; best = { n, m }; }
    }
    return best;
  }

  function toSvgElement(text, sizePx = 180) {
    const { n, m } = buildMatrix(text);
    const q = 4; // 4-module quiet zone (ISO required)
    const vb = n + q * 2;
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns, "svg");
    svg.setAttribute("viewBox", `0 0 ${vb} ${vb}`);
    svg.setAttribute("width", String(sizePx));
    svg.setAttribute("height", String(sizePx));
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", "QR Code");
    svg.style.background = "#ffffff";
    svg.style.borderRadius = "12px";
    svg.style.maxWidth = "100%";
    svg.style.height = "auto";
    const bg = document.createElementNS(ns, "rect");
    bg.setAttribute("width", String(vb));
    bg.setAttribute("height", String(vb));
    bg.setAttribute("fill", "#ffffff");
    svg.appendChild(bg);
    let d = "";
    for (let r = 0; r < n; r++) {
      for (let c = 0; c < n; c++) {
        if (m[r][c]) d += `M${c + q},${r + q}h1v1h-1z`;
      }
    }
    const path = document.createElementNS(ns, "path");
    path.setAttribute("d", d);
    path.setAttribute("fill", "#070b12");
    svg.appendChild(path);
    return svg;
  }

  return { buildMatrix, toSvgElement, formatBits };
})();
