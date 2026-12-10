import { gsap } from "gsap";
import type { Container } from "pixi.js";

export const MIN_SCALE = 0.25;
export const MAX_SCALE = 4;

const clamp = (s: number) => Math.min(MAX_SCALE, Math.max(MIN_SCALE, s));

export interface View {
  x: number;
  y: number;
  s: number;
}

interface Size {
  width: number;
  height: number;
}

/** Pan/zoom aplicados ao container `world`. `changed` avisa quando a escala assenta. */
export class Camera {
  private tween: gsap.core.Tween | null = null;
  private target = 1;

  constructor(
    private world: Container,
    private screen: () => Size,
    private changed: (scale: number) => void,
  ) {}

  get scale() {
    return this.world.scale.x;
  }

  toWorld(sx: number, sy: number) {
    return { x: (sx - this.world.x) / this.scale, y: (sy - this.world.y) / this.scale };
  }

  /** Ponto do mundo no centro da vista. */
  center() {
    const { width, height } = this.screen();
    return this.toWorld(width / 2, height / 2);
  }

  stop() {
    this.tween?.kill();
    this.tween = null;
  }

  panBy(dx: number, dy: number) {
    this.stop();
    this.world.x += dx;
    this.world.y += dy;
  }

  /** Zoom suave mantendo fixo o ponto sob (sx, sy). */
  zoomAt(sx: number, sy: number, factor: number) {
    const base = this.tween ? this.target : this.scale;
    this.target = clamp(base * factor);
    const anchor = this.toWorld(sx, sy);
    const p = { s: this.scale };
    this.stop();
    this.tween = gsap.to(p, {
      s: this.target,
      duration: 0.18,
      ease: "power2.out",
      onUpdate: () => {
        this.world.scale.set(p.s);
        this.world.position.set(sx - anchor.x * p.s, sy - anchor.y * p.s);
      },
      onComplete: () => this.settle(),
    });
  }

  /** Leva o ponto (wx, wy) do mundo ao centro da vista. */
  centerOn(wx: number, wy: number, scale = this.scale, animate = true, duration = 0.45) {
    const { width, height } = this.screen();
    this.goTo({ x: width / 2 - wx * scale, y: height / 2 - wy * scale, s: scale }, animate, duration);
  }

  /** Posição e escala atuais, para voltar a elas com `goTo`. */
  save(): View {
    return { x: this.world.x, y: this.world.y, s: this.scale };
  }

  goTo(to: View, animate = true, duration = 0.45) {
    this.stop();
    this.target = to.s;
    if (!animate) {
      this.world.position.set(to.x, to.y);
      this.world.scale.set(to.s);
      this.changed(to.s);
      return;
    }
    const p = { x: this.world.x, y: this.world.y, s: this.scale };
    this.tween = gsap.to(p, {
      ...to,
      duration,
      ease: "power3.inOut",
      onUpdate: () => {
        this.world.position.set(p.x, p.y);
        this.world.scale.set(p.s);
      },
      onComplete: () => this.settle(),
    });
  }

  reset(animate = true, scale = 1) {
    this.centerOn(0, 0, scale, animate);
  }

  private settle() {
    this.tween = null;
    this.changed(this.scale);
  }
}
