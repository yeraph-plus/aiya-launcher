import { mount } from 'svelte';
import './assets/global.css';
import Index from './Index.svelte';

window.addEventListener('contextmenu', (event) => event.preventDefault());

const app = mount(Index, {
  target: document.getElementById('app')!,
});

export default app;
