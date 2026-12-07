// PERIMETER Windows — logique d'interface (même état que iOS/Android).
// Tout est local. La vérification du signal passe par le cœur Rust
// (perimeter-core) via la commande Tauri `perimeter_verify` quand
// l'app tourne dans Tauri ; hors Tauri, la page reste utilisable en
// mode démo (vérification simulée, signal JSON affiché tel quel).

const state = {
  active: false,
  doctor: false,
  flags: { 'no-face': true, 'no-voice': true, 'no-identify': true, 'no-retain': true },
  subject: 'ephemeral-windows-7f3a',
  expires: 1798765200,
};

const invoke = window.__TAURI__?.core?.invoke ?? null;

function signalJson() {
  return {
    version: 'PERIMETER-1',
    subject: state.subject,
    flags: state.flags,
    allow: state.doctor ? [{ scope: 'doctor', until: state.expires }] : [],
    expires_at: state.expires,
    issued_at: 1798761600,
    signature: null,
  };
}

function render() {
  document.getElementById('signalJson').textContent = JSON.stringify(signalJson(), null, 2);
  const btn = document.getElementById('toggle');
  btn.textContent = state.active ? 'Désactiver PERIMETER' : 'Activer PERIMETER';
  btn.classList.toggle('off', state.active);
  document.getElementById('statusText').textContent = state.active ? 'Protégé' : 'Non protégé';
  document.getElementById('statusDot').classList.toggle('on', state.active);
  document.getElementById('rSeen').textContent = '2';
  document.getElementById('rHonoured').textContent = state.active ? '2' : '0';
  document.getElementById('rStored').textContent = state.active ? '0' : '2';
  document.getElementById('receiptText').textContent = state.active
    ? 'Tout a été respecté, rien n’a été stocké.'
    : 'PERIMETER désactivé : les caméras enregistrent.';
  const blurred = state.active && state.flags['no-face'];
  document.getElementById('leaHead').classList.toggle('blurred', blurred);
  document.getElementById('leaName').textContent = blurred ? 'Personne inconnue' : 'Léa';
  document.getElementById('leaTag').hidden = !blurred;
  document.querySelectorAll('.flag input').forEach((el) => {
    el.checked = state.flags[el.dataset.flag];
  });
}

document.getElementById('toggle').addEventListener('click', () => {
  state.active = !state.active;
  render();
});

document.getElementById('doctor').addEventListener('click', () => {
  state.doctor = !state.doctor;
  render();
});

document.querySelectorAll('.flag input').forEach((el) => {
  el.addEventListener('change', () => {
    state.flags[el.dataset.flag] = el.checked;
    render();
  });
});

document.addEventListener('keydown', (e) => {
  if (e.ctrlKey && e.shiftKey && (e.key === 'P' || e.key === 'p')) {
    e.preventDefault();
    state.active = !state.active;
    render();
  }
});

document.getElementById('verify').addEventListener('click', async () => {
  const out = document.getElementById('verifyResult');
  const json = document.getElementById('signalJson').textContent;
  if (invoke) {
    try {
      const res = await invoke('perimeter_verify', { signalJson: json });
      out.textContent = res.valid
        ? '✓ ' + res.message + ' (vérifié par perimeter-core, en local.)'
        : '✗ ' + res.message;
    } catch (err) {
      out.textContent = 'Erreur de vérification : ' + err;
    }
  } else {
    out.textContent = 'Hors Tauri : vérification Rust non disponible ici — lancez l’app Tauri pour la vraie vérification locale.';
  }
});

render();
