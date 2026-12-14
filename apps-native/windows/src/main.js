// PERIMETER Windows v0.6.0 — logique d'interface locale (Tauri 2 + perimeter-core).
// Tout est local : aucun appel réseau, aucune donnée personnelle envoyée.
// Dans Tauri 2 (`withGlobalTauri: true`), toutes les opérations cryptographiques,
// BLE 10 octets, cadrage GATT 512 octets et vérifications de reçus v2 passent par
// le vrai cœur Rust `perimeter-core`. En aperçu navigateur hors Tauri, un repli
// local strictement conforme au format binaire garde la console interactive.

const STORAGE_KEY = 'perimeter.windows.v06';
const DEFAULT_GATT_MAX_BYTES = 512;
const DEFAULT_ROTATION_SECS = 15 * 60;
const SIGNAL_LIFETIME_SECS = 3600;
const DEFAULT_BLE_SERVICE_UUID = '50455249-4D45-5445-5200-000000000001';

const invoke = window.__TAURI__?.core?.invoke ?? null;

function nowUnix() {
  return Math.floor(Date.now() / 1000);
}

function randomUint32() {
  if (window.crypto?.getRandomValues) {
    const arr = new Uint32Array(1);
    window.crypto.getRandomValues(arr);
    return arr[0] >>> 0;
  }
  return Math.floor(Math.random() * 0xffffffff) >>> 0;
}

function formatHexSpaced(bytes) {
  return Array.from(bytes, (b) => (b & 0xff).toString(16).padStart(2, '0').toUpperCase()).join(' ');
}

function formatHex32(n) {
  return '0x' + (n >>> 0).toString(16).padStart(8, '0').toUpperCase();
}

function loadPersistedState() {
  const now = nowUnix();
  const defaults = {
    active: false,
    doctor: false,
    flags: {
      'no-face': true,
      'no-voice': true,
      'no-identify': true,
      'no-retain': true,
    },
    ephemeralId: randomUint32(),
    ephemeralRotatedAt: now,
  };
  try {
    const raw = window.localStorage?.getItem(STORAGE_KEY);
    if (!raw) return defaults;
    const parsed = JSON.parse(raw);
    return {
      active: Boolean(parsed.active),
      doctor: Boolean(parsed.doctor),
      flags: {
        'no-face': parsed.flags?.['no-face'] ?? true,
        'no-voice': parsed.flags?.['no-voice'] ?? true,
        'no-identify': parsed.flags?.['no-identify'] ?? true,
        'no-retain': parsed.flags?.['no-retain'] ?? true,
      },
      ephemeralId: typeof parsed.ephemeralId === 'number' ? (parsed.ephemeralId >>> 0) : defaults.ephemeralId,
      ephemeralRotatedAt:
        typeof parsed.ephemeralRotatedAt === 'number' ? parsed.ephemeralRotatedAt : now,
    };
  } catch {
    return defaults;
  }
}

function persistState() {
  try {
    window.localStorage?.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Ignore storage quota / privacy mode errors.
  }
}

const state = loadPersistedState();

const protocolMeta = {
  appVersion: '0.6.0',
  bleServiceUuid: DEFAULT_BLE_SERVICE_UUID,
  gattMaxPayloadBytes: DEFAULT_GATT_MAX_BYTES,
  ephemeralIdRotationSecs: DEFAULT_ROTATION_SECS,
  bleStatus:
    'Aperçu navigateur (hors Tauri) — lancez l’app Tauri pour les commandes Rust perimeter-core. Radio BLE Windows non branchée.',
};

function currentSubject() {
  return `ephemeral-windows-${(state.ephemeralId >>> 0).toString(16).padStart(8, '0')}`;
}

function buildSignalObject() {
  const issuedAt = nowUnix();
  const expiresAt = issuedAt + SIGNAL_LIFETIME_SECS;
  return {
    version: 'PERIMETER-1',
    subject: currentSubject(),
    flags: { ...state.flags },
    allow: state.doctor ? [{ scope: 'doctor', until: expiresAt }] : [],
    expires_at: expiresAt,
    issued_at: issuedAt,
    signature: null,
  };
}

function flagsMask() {
  return (
    (state.flags['no-face'] ? 0x01 : 0) |
    (state.flags['no-voice'] ? 0x02 : 0) |
    (state.flags['no-identify'] ? 0x04 : 0) |
    (state.flags['no-retain'] ? 0x08 : 0)
  );
}

// Repli JS strictement identique à perimeter_core::BleAdvertisement::encode
function encodeBleFallback(expiresAt, ephemeralId) {
  const buf = new Uint8Array(10);
  const view = new DataView(buf.buffer);
  buf[0] = 0x02;
  buf[1] = flagsMask();
  view.setUint32(2, expiresAt >>> 0, true);
  view.setUint32(6, ephemeralId >>> 0, true);
  return buf;
}

// Repli JS strictement identique à perimeter_core::encode_gatt_signal
function encodeGattFallback(signalJsonStr) {
  const utf8 = new TextEncoder().encode(signalJsonStr);
  const totalLen = utf8.length + 2;
  const maxBytes = protocolMeta.gattMaxPayloadBytes;
  if (utf8.length === 0) {
    return { ok: false, byte_len: 0, max_bytes: maxBytes, error: 'Charge GATT vide.' };
  }
  if (totalLen > maxBytes) {
    return {
      ok: false,
      byte_len: totalLen,
      max_bytes: maxBytes,
      error: `Charge GATT trop longue : ${totalLen} octets, maximum ${maxBytes}.`,
    };
  }
  return { ok: true, byte_len: totalLen, max_bytes: maxBytes, error: null };
}

function canonicalStringJs(sig) {
  const allow = (sig.allow || [])
    .map((a) => `${a.scope}:${a.until}`)
    .sort()
    .join(',');
  const f = sig.flags || {};
  return [
    'PERIMETER-1',
    sig.subject,
    f['no-face'] ? 1 : 0,
    f['no-voice'] ? 1 : 0,
    f['no-identify'] ? 1 : 0,
    f['no-retain'] ? 1 : 0,
    sig.expires_at,
    allow,
  ].join('|');
}

async function sha256HexJs(text) {
  if (!window.crypto?.subtle) return null;
  const data = new TextEncoder().encode(text);
  const digest = await window.crypto.subtle.digest('SHA-256', data);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, '0')).join('');
}

let lastSignalObj = buildSignalObject();
let lastSignalJsonCompact = JSON.stringify(lastSignalObj);
let lastReceiptEditedByUser = false;

function maybeRotateEphemeral() {
  const now = nowUnix();
  if (now - state.ephemeralRotatedAt >= protocolMeta.ephemeralIdRotationSecs) {
    state.ephemeralId = randomUint32();
    state.ephemeralRotatedAt = now;
    persistState();
  }
}

function updateRotationCountdown() {
  const elapsed = Math.max(0, nowUnix() - state.ephemeralRotatedAt);
  const remaining = Math.max(0, protocolMeta.ephemeralIdRotationSecs - elapsed);
  const mins = Math.floor(remaining / 60).toString().padStart(2, '0');
  const secs = (remaining % 60).toString().padStart(2, '0');
  const el = document.getElementById('rotationCountdown');
  if (el) el.textContent = `${mins}:${secs}`;
}

function setVerdictBadge(stateCode) {
  const badge = document.getElementById('receiptVerdictBadge');
  badge.className = 'badge';
  switch (stateCode) {
    case 'verified_signed':
      badge.classList.add('badge-ok');
      badge.textContent = 'Vérifié & signé';
      break;
    case 'verified_unsigned':
      badge.classList.add('badge-info');
      badge.textContent = 'Vérifié (non signé)';
      break;
    case 'invalid_signature':
      badge.classList.add('badge-warn');
      badge.textContent = 'Signature invalide';
      break;
    default:
      badge.classList.add('badge-danger');
      badge.textContent = 'Échec';
      break;
  }
}

function renderCheckPills(result) {
  document.querySelectorAll('#receiptChecks .check-pill').forEach((el) => {
    const key = el.dataset.check;
    const passed = Boolean(result[key]);
    el.classList.toggle('pass', passed);
    el.classList.toggle('fail', !passed);
  });
}

async function refreshTelemetry(signalObj, compactJson) {
  const expiresU32 = signalObj.expires_at >>> 0;
  const ephemeralU32 = state.ephemeralId >>> 0;

  let bleBytes;
  let bleSource = 'codec JS (aperçu)';
  if (invoke) {
    try {
      bleBytes = await invoke('perimeter_ble_payload', {
        noFace: Boolean(state.flags['no-face']),
        noVoice: Boolean(state.flags['no-voice']),
        noIdentify: Boolean(state.flags['no-identify']),
        noRetain: Boolean(state.flags['no-retain']),
        expiresAt: expiresU32,
        ephemeralId: ephemeralU32,
      });
      bleSource = 'perimeter-core (Rust)';
    } catch {
      bleBytes = encodeBleFallback(expiresU32, ephemeralU32);
    }
  } else {
    bleBytes = encodeBleFallback(expiresU32, ephemeralU32);
  }

  document.getElementById('bleHex').textContent = formatHexSpaced(bleBytes);
  document.getElementById('bleSourceTag').textContent = bleSource;
  document.getElementById('ephemeralIdReadout').textContent = formatHex32(ephemeralU32);
  document.getElementById('bleServiceUuid').textContent =
    '…' + protocolMeta.bleServiceUuid.slice(-8);

  let gattRes;
  if (invoke) {
    try {
      gattRes = await invoke('perimeter_gatt_encode_signal', { signalJson: compactJson });
    } catch {
      gattRes = encodeGattFallback(compactJson);
    }
  } else {
    gattRes = encodeGattFallback(compactJson);
  }

  const pct = Math.min(100, Math.round((gattRes.byte_len / gattRes.max_bytes) * 100));
  document.getElementById('gattBudgetText').textContent =
    `${gattRes.byte_len} / ${gattRes.max_bytes} o (${pct} %)`;
  const progress = document.getElementById('gattProgress');
  progress.setAttribute('aria-valuenow', String(gattRes.byte_len));
  const fill = document.getElementById('gattBudgetFill');
  fill.style.width = `${pct}%`;
  fill.classList.toggle('warn', gattRes.ok && pct >= 80);
  fill.classList.toggle('over', !gattRes.ok);
}

async function buildAndVerifyReceipt(useExistingInput) {
  const seen = 2;
  const honoured = state.active ? 2 : 0;
  const stored = state.active ? 0 : 2;
  const receiptInput = document.getElementById('receiptJsonInput');
  const placeKeyInput = document.getElementById('placePubKeyInput');
  const msgEl = document.getElementById('receiptVerifyMessage');

  let receiptJsonStr = receiptInput.value.trim();

  if (!useExistingInput || !receiptJsonStr) {
    if (invoke) {
      try {
        receiptJsonStr = await invoke('perimeter_receipt_v2', {
          signalJson: lastSignalJsonCompact,
          camerasSeen: seen,
          honoured,
          stored,
          placeId: 'cafe-demo-local',
        });
      } catch {
        receiptJsonStr = '';
      }
    }
    if (!receiptJsonStr) {
      const hash = (await sha256HexJs(canonicalStringJs(lastSignalObj))) || '0'.repeat(64);
      receiptJsonStr = JSON.stringify({
        version: 'PERIMETER-2',
        cameras_seen: seen,
        honoured,
        stored,
        timestamp: nowUnix(),
        place_id: 'cafe-demo-local',
        signal_hash: hash,
        camera_signature: null,
      });
    }
    try {
      receiptInput.value = JSON.stringify(JSON.parse(receiptJsonStr), null, 2);
    } catch {
      receiptInput.value = receiptJsonStr;
    }
  }

  const placeKey = placeKeyInput.value.trim() || null;

  if (invoke) {
    try {
      const res = await invoke('perimeter_verify_receipt', {
        receiptJson: receiptInput.value,
        signalJson: lastSignalJsonCompact,
        placePublicKeyHex: placeKey,
      });
      setVerdictBadge(res.state);
      renderCheckPills(res);
      msgEl.textContent = res.message;
      return;
    } catch (err) {
      setVerdictBadge('failed');
      msgEl.textContent = `Erreur vérificateur Rust : ${err}`;
      return;
    }
  }

  // Repli local navigateur (hors Tauri)
  try {
    const r = JSON.parse(receiptInput.value);
    const expectedHash = await sha256HexJs(canonicalStringJs(lastSignalObj));
    const now = nowUnix();
    const checks = {
      signal_hash_matches: expectedHash !== null && r.signal_hash === expectedHash,
      signal_valid_at_receipt:
        lastSignalObj.version === 'PERIMETER-1' &&
        typeof r.timestamp === 'number' &&
        r.timestamp <= lastSignalObj.expires_at,
      stored_is_zero: r.stored === 0,
      honoured_all_seen: r.honoured === r.cameras_seen,
      timestamp_not_in_future: typeof r.timestamp === 'number' && r.timestamp <= now,
    };
    const ok = Object.values(checks).every(Boolean);
    setVerdictBadge(ok ? 'verified_unsigned' : 'failed');
    renderCheckPills(checks);
    msgEl.textContent = ok
      ? 'Aperçu navigateur : 5/5 contrôles locaux OK (non signé — lancez Tauri pour perimeter-core).'
      : 'Aperçu navigateur : au moins un contrôle local échoue (ex. caméras non respectées ou images stockées).';
  } catch {
    setVerdictBadge('failed');
    renderCheckPills({});
    msgEl.textContent = 'JSON de reçu v2 invalide.';
  }
}

async function render() {
  maybeRotateEphemeral();
  lastSignalObj = buildSignalObject();
  lastSignalJsonCompact = JSON.stringify(lastSignalObj);

  document.getElementById('signalJson').textContent = JSON.stringify(lastSignalObj, null, 2);

  // État principal & sous-titre dynamique (#status-subtitle)
  const toggleBtn = document.getElementById('toggle');
  const toggleLabel = document.getElementById('toggleLabel');
  const toggleIconOn = document.getElementById('toggleIconOn');
  const toggleIconOff = document.getElementById('toggleIconOff');
  const statusCard = document.getElementById('statusCard');
  const brandMark = document.getElementById('brandMark');
  const statusBadge = document.getElementById('statusBadge');

  toggleLabel.textContent = state.active ? 'Désactiver PERIMETER' : 'Activer PERIMETER';
  toggleBtn.classList.toggle('off', state.active);
  toggleIconOn.hidden = state.active;
  toggleIconOff.hidden = !state.active;

  statusCard.classList.toggle('active', state.active);
  brandMark.classList.toggle('active', state.active);

  document.getElementById('statusText').textContent = state.active ? 'Protégé' : 'Non protégé';
  document.getElementById('statusDot').classList.toggle('on', state.active);
  document.getElementById('status-subtitle').textContent = state.active
    ? 'Signal PERIMETER actif : les caméras qui honorent le signal protègent toute la scène.'
    : 'Aucune protection active : les caméras enregistrent.';

  statusBadge.textContent = state.active ? 'Actif' : 'Inactif';
  statusBadge.className = state.active ? 'badge badge-ok' : 'badge badge-danger';

  const expTime = new Date(lastSignalObj.expires_at * 1000).toLocaleTimeString('fr-FR', {
    hour: '2-digit',
    minute: '2-digit',
  });
  document.getElementById('expiryMeta').textContent = `Expire à ${expTime} (+1 h)`;

  // Drapeaux
  document.querySelectorAll('.flag-row input').forEach((el) => {
    el.checked = Boolean(state.flags[el.dataset.flag]);
  });
  document.getElementById('flagsMaskChip').textContent =
    '0x' + flagsMask().toString(16).padStart(2, '0').toUpperCase();

  // Exception médecin (#doctor) — état actif visuel + aria-pressed
  const doctorBtn = document.getElementById('doctor');
  doctorBtn.classList.toggle('active', state.doctor);
  doctorBtn.setAttribute('aria-pressed', String(state.doctor));
  document.getElementById('doctorState').textContent = state.doctor ? 'Autorisé (1 h)' : 'Inactif';

  // Caméra simulée
  const blurred = state.active && state.flags['no-face'];
  document.getElementById('leaHead').classList.toggle('blurred', blurred);
  document.getElementById('leaFrame').classList.toggle('protected', blurred);
  document.getElementById('leaName').textContent = blurred ? 'Personne inconnue' : 'Léa';
  document.getElementById('leaTag').hidden = !blurred;
  document
    .getElementById('cameraScene')
    .setAttribute(
      'aria-label',
      blurred
        ? 'Caméra simulée : Léa est floutée, Marc et Sam sont visibles.'
        : 'Caméra simulée : tout le monde est visible, aucune protection active.'
    );

  // Compteurs reçu
  document.getElementById('rSeen').textContent = '2';
  document.getElementById('rHonoured').textContent = state.active ? '2' : '0';
  document.getElementById('rStored').textContent = state.active ? '0' : '2';
  document.getElementById('receiptText').textContent = state.active
    ? 'Tout a été respecté, rien n’a été stocké.'
    : 'PERIMETER désactivé : les caméras enregistrent.';

  updateRotationCountdown();
  await refreshTelemetry(lastSignalObj, lastSignalJsonCompact);
  await buildAndVerifyReceipt(lastReceiptEditedByUser);
}

async function initProtocolInfo() {
  const runtimePill = document.getElementById('runtimePill');
  if (invoke) {
    runtimePill.textContent = 'Tauri 2 · perimeter-core';
    runtimePill.classList.add('tauri');
    try {
      const info = await invoke('perimeter_protocol_info');
      protocolMeta.appVersion = info.app_version;
      protocolMeta.bleServiceUuid = info.ble_service_uuid;
      protocolMeta.gattMaxPayloadBytes = info.gatt_max_payload_bytes;
      protocolMeta.ephemeralIdRotationSecs = info.ephemeral_id_rotation_secs;
      protocolMeta.bleStatus = info.ble_status;
      document.getElementById('versionPill').textContent =
        `v${info.app_version} · ${info.protocol}`;
    } catch {
      // Garde les métadonnées par défaut.
    }
  }
  document.getElementById('bleStatusText').textContent = protocolMeta.bleStatus;
}

// Événements
document.getElementById('toggle').addEventListener('click', () => {
  state.active = !state.active;
  lastReceiptEditedByUser = false;
  persistState();
  render();
});

document.getElementById('doctor').addEventListener('click', () => {
  state.doctor = !state.doctor;
  lastReceiptEditedByUser = false;
  persistState();
  render();
});

document.querySelectorAll('.flag-row input').forEach((el) => {
  el.addEventListener('change', () => {
    state.flags[el.dataset.flag] = el.checked;
    lastReceiptEditedByUser = false;
    persistState();
    render();
  });
});

document.getElementById('rotateEphemeral').addEventListener('click', () => {
  state.ephemeralId = randomUint32();
  state.ephemeralRotatedAt = nowUnix();
  lastReceiptEditedByUser = false;
  persistState();
  render();
});

document.getElementById('receiptJsonInput').addEventListener('input', () => {
  lastReceiptEditedByUser = true;
});

document.getElementById('generateReceiptBtn').addEventListener('click', () => {
  lastReceiptEditedByUser = false;
  buildAndVerifyReceipt(false);
});

document.getElementById('verifyReceiptBtn').addEventListener('click', () => {
  buildAndVerifyReceipt(true);
});

document.getElementById('verify').addEventListener('click', async () => {
  const out = document.getElementById('verifyResult');
  if (invoke) {
    try {
      const res = await invoke('perimeter_verify', { signalJson: lastSignalJsonCompact });
      out.textContent = res.valid
        ? `Valide — ${res.message} (perimeter-core local, hash ${res.signal_hash?.slice(0, 12)}…)`
        : `Invalide — ${res.message}`;
    } catch (err) {
      out.textContent = `Erreur de vérification : ${err}`;
    }
  } else {
    out.textContent =
      'Hors Tauri : vérification Rust indisponible ici — lancez l’app Tauri pour vérifier via perimeter-core.';
  }
});

document.getElementById('copySignal').addEventListener('click', async () => {
  const btn = document.getElementById('copySignal');
  try {
    await navigator.clipboard.writeText(document.getElementById('signalJson').textContent);
    btn.textContent = 'Copié';
    setTimeout(() => {
      btn.textContent = 'Copier le JSON';
    }, 1400);
  } catch {
    btn.textContent = 'Copie indisponible';
  }
});

document.addEventListener('keydown', (e) => {
  if (e.ctrlKey && e.shiftKey && (e.key === 'P' || e.key === 'p')) {
    e.preventDefault();
    state.active = !state.active;
    lastReceiptEditedByUser = false;
    persistState();
    render();
  }
});

setInterval(updateRotationCountdown, 1000);

initProtocolInfo().then(() => render());
