// The live previews: the examples of the gallery, compiled to WebAssembly
// (`examples/gallery-web`), each drawn by iced into a canvas of its own.
import { createSignal } from "solid-js";

export interface Previews {
  mount(target: string, page: string, example: number): boolean;
  unmount(target: string): void;
  setTheme(dark: boolean, base: string, accent: string, radius: string): void;
  themeCode(dark: boolean, base: string, accent: string, radius: string): string;
}

declare global {
  interface Window {
    shadcnIcedPreviewResized?: (target: string, height: number) => void;
    shadcnIcedPreviewWheel?: (captured: boolean) => void;
  }
}

const [api, setApi] = createSignal<Previews>();
const [crashed, setCrashed] = createSignal(false);

/** The previews, once they are loaded. */
export const previews = api;

/** Whether the previews stopped: a panic of iced ends all of them. */
export const previewsCrashed = crashed;

let loading: Promise<Previews> | undefined;

/**
 * Lets iced fall back to its software renderer when WebGPU has no adapter.
 * iced picks its renderer by trying them on the canvas, and wgpu takes the
 * canvas with a `webgpu` context before it finds no adapter, so the 2D
 * context of the software renderer then fails. Without an adapter, the
 * canvases have no `webgpu` context: wgpu fails right away instead.
 */
async function hideWebGpuWithoutAdapter() {
  const gpu = (navigator as Navigator & { gpu?: { requestAdapter(): Promise<unknown> } }).gpu;
  const adapter = await gpu?.requestAdapter().catch(() => null);
  if (adapter) return;

  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, type: string, ...args: unknown[]) {
    return type === "webgpu" ? null : getContext.call(this, type, ...(args as []));
  } as typeof getContext;
}

/** The ResizeObserver winit registered for each canvas it created. */
const canvasObservers = new Map<HTMLCanvasElement, { observer: ResizeObserver; callback: ResizeObserverCallback }>();

/**
 * Reports `rect` as the size of `canvas` to winit. winit learns the size
 * of its canvas from a ResizeObserver, whose first delivery happens after
 * the task that creates the window, but iced configures the surface of
 * the window in that same task: with a size of zero, which both wgpu and
 * vello-cpu reject with a panic. Reporting the size once the canvas is in
 * the document (winit read it as zero while the canvas floats detached)
 * gives it a real size before the surface is configured; the observer
 * then reports the size of the canvas itself as usual.
 */
function seedCanvasSize(canvas: HTMLCanvasElement, rect: DOMRect) {
  const pending = canvasObservers.get(canvas);
  if (!pending) return;
  canvasObservers.delete(canvas);

  if (rect.width <= 0 || rect.height <= 0) return;

  const scale = window.devicePixelRatio || 1;
  const entry = {
    target: canvas,
    contentRect: {
      x: rect.x,
      y: rect.y,
      width: rect.width,
      height: rect.height,
      top: rect.top,
      right: rect.right,
      bottom: rect.bottom,
      left: rect.left,
    },
    contentBoxSize: [{ inlineSize: rect.width, blockSize: rect.height }],
    borderBoxSize: [{ inlineSize: rect.width, blockSize: rect.height }],
    devicePixelContentBoxSize: [{ inlineSize: rect.width * scale, blockSize: rect.height * scale }],
  } as unknown as ResizeObserverEntry;

  pending.callback([entry], pending.observer);
}

/** The size a canvas takes over from the element it replaces. */
function takenSize(canvas: HTMLCanvasElement, before: DOMRect): DOMRect {
  const after = canvas.getBoundingClientRect();
  return after.width > 0 && after.height > 0 ? after : before;
}

/** Remembers the callbacks winit registers for its canvases (see above). */
function rememberCanvasObservers() {
  const RealResizeObserver = window.ResizeObserver;
  class CanvasResizeObserver extends RealResizeObserver {
    readonly callback: ResizeObserverCallback;

    constructor(callback: ResizeObserverCallback) {
      super(callback);
      this.callback = callback;
    }

    observe(target: Element, options?: ResizeObserverOptions) {
      if (target instanceof HTMLCanvasElement) {
        canvasObservers.set(target, { observer: this, callback: this.callback });
      }
      super.observe(target, options);
    }
  }
  window.ResizeObserver = CanvasResizeObserver as typeof ResizeObserver;

  const replaceWith = Element.prototype.replaceWith;
  Element.prototype.replaceWith = function (this: Element, ...nodes: (string | Node)[]) {
    const before = this.getBoundingClientRect();
    const result = replaceWith.apply(this, nodes);
    for (const node of nodes) {
      if (node instanceof HTMLCanvasElement) {
        seedCanvasSize(node, takenSize(node, before));
      }
    }
    return result;
  } as typeof Element.prototype.replaceWith;

  const appendChild = Node.prototype.appendChild;
  Node.prototype.appendChild = function (this: Node, child: Node) {
    const result = appendChild.call(this, child);
    if (child instanceof HTMLCanvasElement) {
      const parent = this instanceof Element ? this.getBoundingClientRect() : child.getBoundingClientRect();
      seedCanvasSize(child, takenSize(child, parent));
    }
    return result;
  } as typeof Node.prototype.appendChild;
}

/** Loads the previews (once). */
export function loadPreviews(): Promise<Previews> {
  loading ??= (async () => {
    await hideWebGpuWithoutAdapter();
    rememberCanvasObservers();
    window.addEventListener("error", (event) => {
      if (event.error instanceof WebAssembly.RuntimeError) setCrashed(true);
    });

    const base = import.meta.env.BASE_URL.replace(/\/$/, "");
    const url = new URL(`${base}/wasm/gallery_web.js`, location.origin).href;
    const module = await import(/* @vite-ignore */ url);
    await module.default();

    const loaded = module as Previews;
    setApi(() => loaded);
    return loaded;
  })();

  return loading;
}

const resized = new Map<string, (height: number) => void>();

/** Listens to the natural height of the preview mounted on `target`. */
export function onResized(target: string, listener: (height: number) => void) {
  resized.set(target, listener);
  return () => resized.delete(target);
}

if (typeof window !== "undefined") {
  window.shadcnIcedPreviewResized = (target, height) => resized.get(target)?.(height);
  window.shadcnIcedPreviewWheel = (captured) => (wheelCaptured = captured);
}

/** Whether the preview under the wheel event being dispatched used it. */
let wheelCaptured: boolean | undefined;

/** Holds back the cancel of winit, before it handles the event. */
function holdWheel(event: WheelEvent) {
  if (!(event.target instanceof HTMLCanvasElement)) return;
  wheelCaptured = undefined;
  event.preventDefault = () => {};
}

/** Cancels the event unless iced said it did not use it. */
function settleWheel(event: WheelEvent) {
  if (!(event.target instanceof HTMLCanvasElement)) return;
  if (wheelCaptured !== false) Event.prototype.preventDefault.call(event);
  wheelCaptured = undefined;
}

/**
 * Lets the browser scroll the page over the preview in `frame`, as it does
 * elsewhere, unless the preview uses the wheel event (e.g. a scroll area).
 * winit cancels every wheel event over its canvas, so its cancel is held back
 * until iced, which handles the event within the listener of winit, tells
 * whether it used it. Without an answer (an overlay of the preview used it),
 * the event stays cancelled.
 */
export function scrollOver(frame: HTMLElement) {
  frame.addEventListener("wheel", holdWheel, { capture: true, passive: true });
  frame.addEventListener("wheel", settleWheel, { passive: false });

  return () => {
    frame.removeEventListener("wheel", holdWheel, { capture: true });
    frame.removeEventListener("wheel", settleWheel);
  };
}

const nextFrame = () => new Promise((resolve) => requestAnimationFrame(resolve));

/**
 * Draws the first frame of a preview: iced misses the first redraw of a
 * window opened after the start of the event loop, until the window resizes.
 */
export async function wake(frame: HTMLElement) {
  // One frame after the other.
  // oxlint-disable no-await-in-loop
  for (let i = 0; i < 600; i++) {
    const canvas = frame.querySelector("canvas");
    if (canvas) {
      await nextFrame();
      canvas.style.height = "calc(100% - 1px)";
      await nextFrame();
      await nextFrame();
      canvas.style.height = "100%";
      return;
    }
    await nextFrame();
  }
}
