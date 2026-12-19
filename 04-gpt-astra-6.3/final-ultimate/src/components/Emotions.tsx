import { Droplet, EyeClosed, Zap } from 'lucide-react';
import { EMOTIONS, type EmotionId, type EyeConfig, type EyeController } from '../eye';

// A compact eyelid drawing for each expression. The order is independent of the ABI.
const drawings: [EmotionId, string, string, string?][] = [
  [
    'neutral',
    'Нейтрально',
    'M3 13Q16 -2 29 13Q16 27 3 13Z M21 13a5 5 0 1 1-10 0a5 5 0 1 1 10 0',
    'M18 13a2 2 0 1 1-4 0a2 2 0 1 1 4 0',
  ],
  [
    'shock',
    'Шок',
    'M3 14C7 1 25 1 29 14C24 25 8 25 3 14Z M10 2l-1 -2M16 2V0M22 2l1 -2 M20 13a4 4 0 1 1-8 0a4 4 0 1 1 8 0',
  ],
  [
    'fear',
    'Страх',
    'M2 15Q15 -2 30 15Q16 26 2 15Z M4 8L12 3M28 8L20 3 M19 14a3 3 0 1 1-6 0a3 3 0 1 1 6 0 M12 22h8',
  ],
  ['rage', 'Ярость', 'M3 8L28 14Q12 27 3 8Z M4 3L29 11 M12 11Q14 21 20 13'],
  ['disgust', 'Отвращение', 'M2 14Q11 8 30 11Q16 24 2 14Z M5 6Q16 10 26 4 M11 12Q13 20 20 11'],
  [
    'sadness',
    'Грусть',
    'M3 16Q15 4 29 15Q16 22 3 16Z M4 10Q11 8 13 4 M12 12Q15 21 20 12 M25 18q-4 5 0 5q4 0 0 -5Z',
  ],
  ['love', 'Симпатия', 'M3 13Q16 0 29 13Q16 26 3 13Z M16 17L12 13C9 9 15 8 16 11C17 8 23 9 20 13Z'],
  [
    'strongly-in-love',
    'Любовь',
    'M2 14Q16 -2 30 14Q16 28 2 14Z M16 3V1 M9 5L7 2 M23 5L25 2',
    'M16 18L11 13C8 9 14 7 16 11C18 7 24 9 21 13Z',
  ],
  [
    'focus',
    'Фокус',
    'M2 13Q16 1 30 13Q16 25 2 13Z M20 13a4 4 0 1 1-8 0a4 4 0 1 1 8 0 M16 2V6M16 20v3M1 13h5M26 13h5',
  ],
  ['sleepy', 'Сонливость', 'M3 12Q16 16 29 12Q16 25 3 12Z M6 8Q15 11 26 8 M12 14Q16 20 20 14'],
  ['hunt', 'Охота', 'M2 11Q17 8 30 6Q27 24 2 11Z M9 12Q15 20 22 9', 'M16 10L18 11L16 16L14 11Z'],
  [
    'dream',
    'Сон',
    'M3 11Q16 22 29 11 M8 15L5 18M13 17L12 21M19 17L20 21M24 15L27 18M19 3h4l-4 5h4M26 0h3l-3 4h3',
  ],
  [
    'curiosity',
    'Интерес',
    'M2 15Q13 0 30 13Q16 26 2 15Z M5 7Q11 1 19 3 M23 12a4 4 0 1 1-8 0a4 4 0 1 1 8 0',
    'M21 12a2 2 0 1 1-4 0a2 2 0 1 1 4 0',
  ],
  ['suspicion', 'Подозрение', 'M2 14L29 10Q20 24 2 14Z M4 9L28 4 M12 13Q14 20 20 12'],
  [
    'awe',
    'Восторг',
    'M2 14Q15 -2 30 14Q16 28 2 14Z M16 7Q17 13 22 14Q17 14 16 20Q15 14 10 14Q15 13 16 7Z M25 1V7M22 4H28',
  ],
];

export function Emotions({ controller, config }: { controller: EyeController; config: EyeConfig }) {
  const pct = Math.round(config.intensity * 100);
  return (
    <div className="moods">
      <div className="expressions" role="group" aria-label="Эмоции">
        {drawings.map(([id, name, outline, fill]) => (
          <button
            key={id}
            aria-pressed={config.emotion === id}
            title={`${EMOTIONS[id].label}: ${EMOTIONS[id].cue}`}
            onClick={() => controller.setEmotion(id)}
          >
            <svg
              aria-hidden="true"
              viewBox="0 0 32 25"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.55"
              strokeLinecap="round"
              strokeLinejoin="round"
            >
              <path d={outline} />
              {fill && <path d={fill} fill="currentColor" stroke="none" />}
            </svg>
            {name}
          </button>
        ))}
      </div>
      <label className="strength">
        Интенсивность <output>{pct}%</output>
        <input
          type="range"
          min="0"
          max="100"
          value={pct}
          style={{ background: `linear-gradient(to right,var(--accent) ${pct}%, #34343f ${pct}%)` }}
          onChange={(e) => controller.setIntensity(Number(e.target.value) / 100)}
        />
      </label>
      <button
        className="switcher"
        role="switch"
        aria-checked={config.autoReturn}
        onClick={() => controller.setConfig({ autoReturn: !config.autoReturn })}
      >
        Автовозврат к нейтральной
        <i />
      </button>
      <section className="quick">
        <h3>Быстрые действия</h3>
        <div>
          <button onClick={() => controller.blink()}>
            <EyeClosed />
            Моргнуть
          </button>
          <button onClick={() => controller.triggerTear()}>
            <Droplet />
            Слеза
          </button>
          <button onClick={() => controller.startle(0.95)}>
            <Zap />
            Испуг
          </button>
        </div>
      </section>
    </div>
  );
}
