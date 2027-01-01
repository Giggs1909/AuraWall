import { spring, type SpringOptions } from './physics';

/** Reactive scalar driven by physics.spring() on requestAnimationFrame. */
export class SpringValue {
  value = $state(0);
  private target = 0;
  private velocity = 0;
  private raf = 0;
  private last = 0;
  private opts: SpringOptions;

  constructor(initial = 0, opts: SpringOptions = {}) {
    this.value = initial;
    this.target = initial;
    this.opts = opts;
  }

  set(target: number): void {
    this.target = target;
    if (!this.raf) {
      this.last = performance.now();
      this.raf = requestAnimationFrame(this.tick);
    }
  }

  snap(v: number): void {
    this.cancel();
    this.target = v;
    this.velocity = 0;
    this.value = v;
  }

  cancel(): void {
    if (this.raf) cancelAnimationFrame(this.raf);
    this.raf = 0;
  }

  private tick = (now: number): void => {
    const dt = Math.max(0.001, (now - this.last) / 1000);
    this.last = now;
    const next = spring(this.value, this.target, this.velocity, dt, this.opts);
    this.value = next.value;
    this.velocity = next.velocity;
    if (next.value !== this.target || Math.abs(next.velocity) > 0.01) {
      this.raf = requestAnimationFrame(this.tick);
    } else {
      this.value = this.target;
      this.raf = 0;
    }
  };
}
