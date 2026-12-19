import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';
import type { ComponentType } from 'react';

export function start(App: ComponentType) {
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
