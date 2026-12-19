import schema from './motion.json';
export { schema };
export type Key = keyof typeof schema;
export type Motion = Record<Key, number>;
export const keys = Object.keys(schema) as Key[];
export function motion(raw?: unknown) {
  const out = {} as Motion;
  for (const k of keys) {
    const [lo, hi, d, s] = schema[k];
    const v = (raw as Partial<Motion> | null)?.[k];
    out[k] =
      typeof v === 'number' && Number.isFinite(v) ? Math.max(lo, Math.min(hi, s === 1 ? Math.round(v) : v)) : d;
  }
  return out;
}
export const styles = {
  Calm: motion({
    life: 0.34,
    duration: 850,
    stagger: 36,
    overshoot: 0,
    breath: 0.7,
    frequency: 0.65,
    lidD: 48,
    amplitude: 0.6,
    double: 0.03,
  }),
  Natural: motion(),
  Expressive: motion({
    life: 1,
    duration: 390,
    stagger: 32,
    overshoot: 0.16,
    breath: 1.2,
    frequency: 1.15,
    browK: 460,
    double: 0.18,
  }),
  Intense: motion({
    life: 1.22,
    duration: 260,
    stagger: 15,
    overshoot: 0.23,
    frequency: 1.4,
    amplitude: 1.15,
    lidK: 610,
    gazeK: 690,
    double: 0.25,
  }),
};
