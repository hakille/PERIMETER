/**
 * PERIMETER Local Canvas / ImageData Redaction Pipeline.
 *
 * Pure pixel redaction (blur, pixelate, silhouette) operating locally on
 * `ImageData`-like RGBA buffers or Canvas2D contexts.
 * - Zero face detection (caller supplies locally detected face rects)
 * - Zero network calls, zero uploads, zero telemetry
 * - Optional `failClosedOnNoRegions` mode: if `no-face` is active (`decision.blur === true`)
 *   but no face regions were detected, redacts the entire frame fail-closed.
 */

import { ERROR_CODES, PerimeterError } from './errors.js';

const VALID_MODES = ['blur', 'pixelate', 'silhouette'];
const VALID_SHAPES = ['rect', 'ellipse'];

function clampInt(val, min, max) {
  return Math.max(min, Math.min(max, Math.round(val)));
}

function insideShape(x, y, x0, y0, x1, y1, shape) {
  if (shape !== 'ellipse') return true;
  const rx = (x1 - x0) / 2;
  const ry = (y1 - y0) / 2;
  if (rx <= 0 || ry <= 0) return false;
  const cx = x0 + rx;
  const cy = y0 + ry;
  const dx = (x + 0.5 - cx) / rx;
  const dy = (y + 0.5 - cy) / ry;
  return dx * dx + dy * dy <= 1;
}

/**
 * Separable 2-pass box blur over an RGBA region (clipped to `shape`).
 */
function applyBoxBlur(src, dst, width, height, region, radius, shape) {
  const x0 = region.x;
  const y0 = region.y;
  const x1 = region.x + region.w;
  const y1 = region.y + region.h;
  if (x1 <= x0 || y1 <= y0) return;

  const rw = x1 - x0;
  const rh = y1 - y0;
  const tmp = new Uint8ClampedArray(rw * rh * 4);

  // Horizontal pass (samples clamped to frame bounds)
  for (let y = y0; y < y1; y++) {
    const rowOff = y * width;
    const tmpRow = (y - y0) * rw;
    for (let x = x0; x < x1; x++) {
      let rSum = 0;
      let gSum = 0;
      let bSum = 0;
      let aSum = 0;
      let count = 0;
      const sx0 = Math.max(0, x - radius);
      const sx1 = Math.min(width - 1, x + radius);
      for (let sx = sx0; sx <= sx1; sx++) {
        const idx = (rowOff + sx) * 4;
        rSum += src[idx];
        gSum += src[idx + 1];
        bSum += src[idx + 2];
        aSum += src[idx + 3];
        count++;
      }
      const outIdx = (tmpRow + (x - x0)) * 4;
      tmp[outIdx] = (rSum / count) | 0;
      tmp[outIdx + 1] = (gSum / count) | 0;
      tmp[outIdx + 2] = (bSum / count) | 0;
      tmp[outIdx + 3] = (aSum / count) | 0;
    }
  }

  // Vertical pass
  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
      if (!insideShape(x, y, x0, y0, x1, y1, shape)) continue;
      let rSum = 0;
      let gSum = 0;
      let bSum = 0;
      let aSum = 0;
      let count = 0;
      const sy0 = Math.max(y0, y - radius);
      const sy1 = Math.min(y1 - 1, y + radius);
      for (let sy = sy0; sy <= sy1; sy++) {
        const idx = ((sy - y0) * rw + (x - x0)) * 4;
        rSum += tmp[idx];
        gSum += tmp[idx + 1];
        bSum += tmp[idx + 2];
        aSum += tmp[idx + 3];
        count++;
      }
      const dstIdx = (y * width + x) * 4;
      dst[dstIdx] = (rSum / count) | 0;
      dst[dstIdx + 1] = (gSum / count) | 0;
      dst[dstIdx + 2] = (bSum / count) | 0;
      dst[dstIdx + 3] = (aSum / count) | 0;
    }
  }
}

/**
 * Pixelate an RGBA region into averaged `blockSize x blockSize` tiles.
 */
function applyPixelate(src, dst, width, region, blockSize, shape) {
  const x0 = region.x;
  const y0 = region.y;
  const x1 = region.x + region.w;
  const y1 = region.y + region.h;
  if (x1 <= x0 || y1 <= y0) return;

  for (let by = y0; by < y1; by += blockSize) {
    const byEnd = Math.min(y1, by + blockSize);
    for (let bx = x0; bx < x1; bx += blockSize) {
      const bxEnd = Math.min(x1, bx + blockSize);
      let rSum = 0;
      let gSum = 0;
      let bSum = 0;
      let aSum = 0;
      let count = 0;

      for (let y = by; y < byEnd; y++) {
        for (let x = bx; x < bxEnd; x++) {
          const idx = (y * width + x) * 4;
          rSum += src[idx];
          gSum += src[idx + 1];
          bSum += src[idx + 2];
          aSum += src[idx + 3];
          count++;
        }
      }
      const rAvg = (rSum / count) | 0;
      const gAvg = (gSum / count) | 0;
      const bAvg = (bSum / count) | 0;
      const aAvg = (aSum / count) | 0;

      for (let y = by; y < byEnd; y++) {
        for (let x = bx; x < bxEnd; x++) {
          if (!insideShape(x, y, x0, y0, x1, y1, shape)) continue;
          const idx = (y * width + x) * 4;
          dst[idx] = rAvg;
          dst[idx + 1] = gAvg;
          dst[idx + 2] = bAvg;
          dst[idx + 3] = aAvg;
        }
      }
    }
  }
}

/**
 * Fill an RGBA region with a solid privacy silhouette color.
 */
function applySilhouette(dst, width, region, color, shape) {
  const x0 = region.x;
  const y0 = region.y;
  const x1 = region.x + region.w;
  const y1 = region.y + region.h;
  if (x1 <= x0 || y1 <= y0) return;

  for (let y = y0; y < y1; y++) {
    for (let x = x0; x < x1; x++) {
      if (!insideShape(x, y, x0, y0, x1, y1, shape)) continue;
      const idx = (y * width + x) * 4;
      dst[idx] = color[0];
      dst[idx + 1] = color[1];
      dst[idx + 2] = color[2];
      dst[idx + 3] = color[3];
    }
  }
}

/**
 * Create a local pixel-redaction pipeline for Canvas2D and pure `ImageData`.
 * @param {{
 *   mode?: 'blur' | 'pixelate' | 'silhouette',
 *   radius?: number,
 *   blockSize?: number,
 *   padRatio?: number,
 *   shape?: 'rect' | 'ellipse',
 *   silhouetteColor?: [number, number, number, number],
 *   failClosedOnNoRegions?: boolean
 * }} [options]
 */
export function createRedactionPipeline(options = {}) {
  const mode = options.mode !== undefined ? options.mode : 'blur';
  if (!VALID_MODES.includes(mode)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_FLAG,
      `Invalid redaction mode "${String(mode)}": expected blur, pixelate, or silhouette`
    );
  }
  const shape = options.shape !== undefined ? options.shape : 'ellipse';
  if (!VALID_SHAPES.includes(shape)) {
    throw new PerimeterError(
      ERROR_CODES.INVALID_FLAG,
      `Invalid redaction shape "${String(shape)}": expected rect or ellipse`
    );
  }
  const radius = options.radius !== undefined ? clampInt(options.radius, 1, 64) : 12;
  const blockSize = options.blockSize !== undefined ? clampInt(options.blockSize, 2, 128) : 12;
  const padRatio =
    typeof options.padRatio === 'number' && Number.isFinite(options.padRatio) && options.padRatio >= 0
      ? options.padRatio
      : 0.15;
  const failClosedOnNoRegions = Boolean(options.failClosedOnNoRegions);
  const silhouetteColor =
    Array.isArray(options.silhouetteColor) && options.silhouetteColor.length === 4
      ? options.silhouetteColor.map((c) => clampInt(c, 0, 255))
      : [18, 24, 38, 255];

  const config = Object.freeze({
    mode,
    radius,
    blockSize,
    padRatio,
    shape,
    silhouetteColor: Object.freeze(silhouetteColor),
    failClosedOnNoRegions,
  });

  function expandRegions(regions, width, height) {
    if (!Array.isArray(regions)) return [];
    const out = [];
    for (const r of regions) {
      if (!r || typeof r.x !== 'number' || typeof r.y !== 'number' || typeof r.w !== 'number' || typeof r.h !== 'number') {
        continue;
      }
      if (r.w <= 0 || r.h <= 0) continue;
      const padX = r.w * padRatio;
      const padY = r.h * padRatio;
      const x0 = Math.max(0, Math.floor(r.x - padX));
      const y0 = Math.max(0, Math.floor(r.y - padY));
      const x1 = Math.min(width, Math.ceil(r.x + r.w + padX));
      const y1 = Math.min(height, Math.ceil(r.y + r.h + padY));
      if (x1 > x0 && y1 > y0) {
        out.push({ x: x0, y: y0, w: x1 - x0, h: y1 - y0 });
      }
    }
    return out;
  }

  function resolveRegions(regionsOrDecision, width, height) {
    if (regionsOrDecision && !Array.isArray(regionsOrDecision) && typeof regionsOrDecision === 'object') {
      // Decision object from decide()
      if (!regionsOrDecision.blur) {
        return { regions: [], shapeOverride: null, applied: false };
      }
      const expanded = expandRegions(regionsOrDecision.regions || [], width, height);
      if (expanded.length === 0 && failClosedOnNoRegions) {
        return {
          regions: [{ x: 0, y: 0, w: width, h: height }],
          shapeOverride: 'rect',
          applied: true,
        };
      }
      return { regions: expanded, shapeOverride: null, applied: expanded.length > 0 };
    }
    const expanded = expandRegions(regionsOrDecision || [], width, height);
    if (expanded.length === 0 && failClosedOnNoRegions) {
      return {
        regions: [{ x: 0, y: 0, w: width, h: height }],
        shapeOverride: 'rect',
        applied: true,
      };
    }
    return { regions: expanded, shapeOverride: null, applied: expanded.length > 0 };
  }

  /**
   * Redact an `ImageData`-like RGBA buffer (`{ width, height, data }`).
   * Returns a new `{ width, height, data: Uint8ClampedArray }` without mutating input.
   * @param {{ width: number, height: number, data: Uint8ClampedArray | Uint8Array }} imageData
   * @param {Array<{ x: number, y: number, w: number, h: number }> | { blur: boolean, regions: Array<{ x: number, y: number, w: number, h: number }> }} regionsOrDecision
   */
  function redactImageData(imageData, regionsOrDecision) {
    if (
      !imageData ||
      typeof imageData.width !== 'number' ||
      typeof imageData.height !== 'number' ||
      !imageData.data ||
      imageData.data.length !== imageData.width * imageData.height * 4
    ) {
      throw new PerimeterError(
        ERROR_CODES.INVALID_JSON,
        'Invalid ImageData: expected { width, height, data } with length === width * height * 4'
      );
    }
    const { width, height, data } = imageData;
    const dst = new Uint8ClampedArray(data);
    const resolved = resolveRegions(regionsOrDecision, width, height);
    if (!resolved.applied) {
      return { width, height, data: dst };
    }

    const activeShape = resolved.shapeOverride || shape;
    for (const region of resolved.regions) {
      if (mode === 'blur') {
        applyBoxBlur(data, dst, width, height, region, radius, activeShape);
      } else if (mode === 'pixelate') {
        applyPixelate(data, dst, width, region, blockSize, activeShape);
      } else {
        applySilhouette(dst, width, region, silhouetteColor, activeShape);
      }
    }

    return { width, height, data: dst };
  }

  /**
   * Redact an HTMLCanvasElement or OffscreenCanvas in place via its 2D context.
   * @param {HTMLCanvasElement | OffscreenCanvas} canvas
   * @param {Array<{ x: number, y: number, w: number, h: number }> | { blur: boolean, regions: Array<{ x: number, y: number, w: number, h: number }> }} regionsOrDecision
   * @returns {boolean} true if redaction was applied
   */
  function redactCanvas(canvas, regionsOrDecision) {
    if (!canvas || typeof canvas.getContext !== 'function') {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Expected a Canvas with getContext("2d")');
    }
    const ctx = canvas.getContext('2d');
    if (!ctx || typeof ctx.getImageData !== 'function' || typeof ctx.putImageData !== 'function') {
      throw new PerimeterError(ERROR_CODES.INVALID_JSON, 'Canvas 2D context unavailable');
    }
    const width = canvas.width;
    const height = canvas.height;
    if (width <= 0 || height <= 0) return false;
    const resolved = resolveRegions(regionsOrDecision, width, height);
    if (!resolved.applied) return false;

    const frame = ctx.getImageData(0, 0, width, height);
    const redacted = redactImageData(frame, regionsOrDecision);
    if (typeof ImageData !== 'undefined') {
      ctx.putImageData(new ImageData(redacted.data, width, height), 0, 0);
    } else {
      frame.data.set(redacted.data);
      ctx.putImageData(frame, 0, 0);
    }
    return true;
  }

  return {
    config,
    expandRegions,
    redactImageData,
    redactCanvas,
  };
}
