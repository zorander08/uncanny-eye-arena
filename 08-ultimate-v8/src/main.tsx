import { start } from './start';
import App from './App';
import { AgentOverlay } from './AgentOverlay';
import { AgentShell } from './AgentShell';
import './tokens.css';

const params = typeof location !== 'undefined' ? new URLSearchParams(location.search) : null;
const mode = params?.get('mode');
const overlayMode = mode === 'overlay' || params?.get('overlay') === '1';
const agentMode = mode === 'agent';
start(overlayMode ? AgentOverlay : agentMode ? AgentShell : App);
