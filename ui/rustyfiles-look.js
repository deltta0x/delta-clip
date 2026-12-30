// Follow the host's appearance snapshot while the window is open.
(() => {
  const style = document.createElement('style');
  document.head.appendChild(style);
  let previous = '';
  const color = v => typeof v === 'string' && /^#[0-9a-f]{6}([0-9a-f]{2})?$/i.test(v) ? v : null;
  async function refreshLook() {
    try {
      const look = await (await fetch('/addon-look', {cache: 'no-store'})).json();
      if (!look || look.version !== 1) return;
      const signature = JSON.stringify(look);
      if (signature === previous) return;
      const c = look.colors || {};
      const rules = [];
      const rule = (selector, property, value) => {
        if (color(value)) rules.push(selector + '{' + property + ':' + value + '!important}');
      };
      rule('html,body', 'background-color', c.window);
      rule('.bg-surface', 'background-color', c.content);
      rule('.bg-surface-card', 'background-color', c.card);
      rule('.bg-surface-well', 'background-color', c.pressed || c.card);
      rule('.text-on-surface,body', 'color', c.text);
      rule('.text-on-surface-muted', 'color', c.text_secondary);
      rule('.border-outline', 'border-color', c.border);
      rule('.border-outline-subtle', 'border-color', c.divider);
      rule('.text-primary', 'color', c.accent || look.accent);
      rule('.bg-primary', 'background-color', c.accent || look.accent);
      rule('.border-primary', 'border-color', c.accent || look.accent);
      rule('.text-on-primary', 'color', c.accent_text);
      const root = document.documentElement.style;
      for (const [key, value] of Object.entries({acc: look.accent, card: c.card, well: c.pressed,
        line: c.border, bg: c.window, text: c.text, on: c.accent_text})) {
        if (color(value)) root.setProperty('--' + key, value);
      }
      if (typeof look.font === 'string' && look.font.length < 128) {
        rules.push('body,button,input,select,textarea,.font-headline,.font-title,.font-body,.font-mono{font-family:' + JSON.stringify(look.font) + ',system-ui,sans-serif!important}');
      }
      if (Number.isInteger(look.text_percent) && look.text_percent >= 75 && look.text_percent <= 125) {
        rules.push('html{font-size:' + look.text_percent + '%}');
      }
      style.textContent = rules.join('\n');
      if (color(look.accent)) window.S.accent = look.accent;
      if (['light','dark','black'].includes(look.theme)) window.S.dark = look.theme !== 'light';
      previous = signature;
      window.ipc.postMessage(JSON.stringify({k:'addon-look-changed'}));
    } catch (_) { /* Keep the last usable appearance. */ }
  }
  refreshLook();
  setInterval(refreshLook, 2000);
})();
