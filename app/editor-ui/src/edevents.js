// STORM Editor — events of the scenario (lot P18.5): the event builder for `[[event]]` (a trigger,
// conditions, actions: message, reinforcements, missions started or cancelled, rules of
// engagement, end), with zone triggers drawn on the map. Plain functions on the scenario data,
// tested under Node; the format is that of `storm-scenario` (requirement F-132). Needs
// edUniqueName, edLabelsOf (edoob.js), xeR4, xeSideNo (edlogic.js).

/** Kinds of trigger and condition (file names) with their English names. */
const XE_EV_KINDS = [['time', 'Time'], ['zone_entered', 'Zone entered'], ['units_lost', 'Units lost'], ['side_losses', 'Side losses'], ['objective', 'Objective']];
/** French and other names the loader accepts, as the kind the editor shows. */
const XE_EV_KIND_OF = { heure: 'time', unit_lost: 'units_lost', unites_perdues: 'units_lost', 'unités_perdues': 'units_lost', unite_perdue: 'units_lost', pertes: 'side_losses', zone: 'zone_entered', objectif: 'objective' };
const xeEvKind = (c) => XE_EV_KIND_OF[(c && c.type) || ''] || (c && c.type) || 'time';

/** A trigger (or condition) of `kind` with the values the editor proposes; a zone around (lat, lon). */
function xeEvCond(kind, lat, lon) {
  if (kind === 'time') return { type: 'time', after_min: 60 };
  if (kind === 'zone_entered') return { type: 'zone_entered', side: 'red', count: 1, zone: { lat: xeR4(lat), lon: xeR4(lon), radius_km: 30 } };
  if (kind === 'units_lost') return { type: 'units_lost', units: [] };
  if (kind === 'side_losses') return { type: 'side_losses', side: 'blue', count: 5 };
  return { type: 'objective' };
}

/** A new event triggered by `kind` (a zone around (lat, lon) for a zone), with a unique name. */
function xeNewEvent(d, kind, lat, lon) {
  const names = new Set((d.event || []).map((e) => e.name));
  const label = (XE_EV_KINDS.find((k) => k[0] === kind) || ['', 'Event'])[1];
  const name = edUniqueName(`${label} event`, names);
  // An event must do something (the loader refuses one without an action): a message to start with.
  return { name, trigger: xeEvCond(kind, lat, lon), message: { en: name } };
}

/** Minute of the start an event fires at, when its trigger is a time (null otherwise). */
function xeEventMinute(d, ev) {
  const tr = ev.trigger || {};
  if (xeEvKind(tr) !== 'time') return null;
  if (tr.at) { const m = Math.round((Date.parse(tr.at) - Date.parse(d.scenario.start)) / 60000); return Number.isFinite(m) ? m : null; }
  return tr.after_min || 0;
}

/** Adds or takes `name` off the list `key` ('reinforce', 'activate', 'cancel') of event i; an
 *  empty list is dropped. Returns whether it is now in the list. */
function xeEventToggle(d, i, key, name, on) {
  const ev = (d.event || [])[i];
  if (!ev) return false;
  const l = new Set(ev[key] || []);
  const want = on == null ? !l.has(name) : on;
  if (want) l.add(name); else l.delete(name);
  if (l.size) ev[key] = [...l]; else delete ev[key];
  return want;
}

/** The units an event brings in (its `reinforce` names) are held out of the world until then:
 *  a unit line dropped on an event row joins them (its own start delay, if any, is kept; the
 *  engine holds it until both). Returns the event's reinforcement list. */
function xeReinforceBy(d, i, unitIdx) {
  const u = (d.unit || [])[unitIdx];
  if (!u) return [];
  xeEventToggle(d, i, 'reinforce', u.name, true);
  return d.event[i].reinforce;
}

/** What an event does, in a few words (the list of the Events step). */
function xeEventSummary(d, ev) {
  const tr = ev.trigger || {};
  const k = xeEvKind(tr);
  const m = xeEventMinute(d, ev);
  const when = k === 'time' ? `T+${m} min` : k === 'zone_entered' ? `${tr.side || 'blue'} enters a zone` : k === 'units_lost' ? `${(tr.units || []).length} units lost` : k === 'side_losses' ? `${tr.count || 1} ${tr.side || 'blue'} losses` : `objective ${tr.objective || '?'}`;
  const does = [ev.message && (ev.message.en || ev.message.fr) ? 'message' : '', (ev.reinforce || []).length ? `${ev.reinforce.length} reinforcements` : '',
    (ev.activate || []).length ? `starts ${ev.activate.length}` : '', (ev.cancel || []).length ? `cancels ${ev.cancel.length}` : '', ev.roe ? `ROE ${ev.roe.side}` : '', ev.end ? `ends: ${ev.end}` : ''].filter(Boolean);
  return `${when}${does.length ? ` → ${does.join(', ')}` : ''}`;
}

/** Renames an event (nothing names events in the format: the name is free, kept unique). */
function xeRenameEvent(d, i, name) {
  const ev = (d.event || [])[i];
  if (!ev || !name || d.event.some((e, k) => k !== i && e.name === name)) return;
  ev.name = name;
}

if (typeof module !== 'undefined') module.exports = { xeEvKind, xeEvCond, xeNewEvent, xeEventMinute, xeEventToggle, xeReinforceBy, xeEventSummary, xeRenameEvent };
