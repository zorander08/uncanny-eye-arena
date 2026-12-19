import { start } from './start';
import App from './App';
import { AgentOverlay } from './AgentOverlay';
import './tokens.css';

const params = typeof location !== 'undefined' ? new URLSearchParams(location.search) : null;
const overlayMode = params?.get('mode') === 'overlay' || params?.get('overlay') === '1';
start(overlayMode ? AgentOverlay : App);
