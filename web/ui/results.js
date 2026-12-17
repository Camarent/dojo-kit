/*
 * ui/results.js — Results component
 * Globals expected: preact, htm, DojoCommon.
 * create(deps) takes { percent, fmtClock } and returns { Results }.
 */
(function (root) {
  'use strict';

  var h = preact.h;
  var html = htm.bind(h);
  var Component = preact.Component;

  var DojoCommon = root.DojoCommon || (typeof require !== 'undefined' ? require('./common.js') : null) || {};
  var renderText = DojoCommon.renderText;
  var cls = DojoCommon.cls;
  var Notice = DojoCommon.Notice;
  // SessionFinish: the four numbers of a finished practice run (same markup as ui/session-finish.js).
  // Defined here so a sandbox that loads only results.js renders it.
  // nextDue is a timestamp in the core clock unit (ms); null when nothing is recorded.
  // Empty state is a muted label, not a stat value: a long label in <b> overflows a phone tile.
  function nextDueValue(t, nextDue) {
    if (nextDue === null || nextDue === undefined) return html`<small class="muted">${t('finish.none')}</small>`;
    return html`<b>${new Date(nextDue).toLocaleString()}</b>`;
  }

  function SessionFinish(p) {
    var t = p.t;
    var f = p.finish;
    return html`<section class="stats session-finish" data-testid="session-finish">
      <h2>${t('finish.title')}</h2>
      <div class="stat" data-testid="finish-answered"><b>${f.answered}</b><span>${t('finish.answered')}</span></div>
      <div class="stat" data-testid="finish-right"><b>${f.right}</b><span>${t('finish.right')}</span></div>
      <div class="stat" data-testid="finish-weak-left"><b>${f.weakLeft}</b><span>${t('finish.weakLeft', { n: f.weakLeft })}</span></div>
      <div class="stat" data-testid="finish-next-due">${nextDueValue(t, f.nextDue)}<span>${t('finish.nextDue')}</span></div>
      <p class="notice" data-testid="finish-no-round">${t('finish.noRound')}</p>
    </section>`;
  }

  function label(t, value) {
    return value === 'known' ? t('session.known') : value === 'again' ? t('session.again') : value === '-' ? t('session.dontKnow') : value;
  }

  function examVerdict(t, sum) {
    return html`<p class=${cls('banner', sum.pass ? 'good' : 'bad')} data-testid="exam-verdict">${sum.estimate ? (sum.pass ? t('results.pass_estimate') : t('results.fail_estimate')) : (sum.pass ? t('results.pass') : t('results.fail'))}</p>`;
  }

  function examParts(t, sum) {
    return html`<section data-testid="exam-parts">
      <h2>${t('results.parts')}</h2>
      <ul class="parts">
        ${sum.parts.map(function (part, i) {
          return html`<li key=${i} data-testid=${'part-' + i}>
            <b>${part.title}</b>: <span>${part.raw} / ${part.total}</span> · <span>${t('results.points', { n: part.points })}</span> · <span class=${part.pass ? 'good' : 'bad'}>${part.pass ? t('results.pass') : t('results.fail')}</span>
          </li>`;
        })}
      </ul>
      <p data-testid="exam-total-points"><b>${t('results.total_points', { n: sum.totalPoints })}</b>${sum.passPoints !== undefined ? ' · ' + t('results.pass_points', { n: sum.passPoints }) : ''}</p>
    </section>`;
  }

  function note(id, text) {
    return html`<p class="notice" data-testid=${id}>${text}</p>`;
  }

  // Stimulus of an item within p.stimuli, or null.
  function stimulusOf(p, item) {
    return item && item.stimulus && p.stimuli ? p.stimuli.filter(function (s) { return s.id === item.stimulus; })[0] : null;
  }

  // Playback props for the per-item play button (never an exam: no once-only lock).
  function audioProps(p, t) {
    var local = p.local;
    var Speech = root.DojoSpeech;
    if (!Speech || !DojoCommon.speechCfg) return null;
    var cfg = DojoCommon.speechCfg(p.course, p.store);
    return { t: t, win: p.win, cfg: cfg, exam: false, uiLang: p.lang, played: local.played, released: {},
      status: local.failed ? 'failed' : Speech.status(cfg, p.win), onFail: function () { local.failed = true; if (local.rerender) local.rerender(); } };
  }

  // Unflagged clip ids of a stimulus when the audio engine is ready, else null.
  function clipFor(p, st) {
    var A = root.DojoAudio;
    var ids = st.audio && st.audio.length ? st.audio.filter(function (id) { return !(p.engine && p.engine.isClipFlagged && p.engine.isClipFlagged(id)); }) : [];
    return ids.length && A && A.ready && A.ready() ? { sid: st.id, ids: ids } : null;
  }

  function playControl(p, t, item, r) {
    var st = stimulusOf(p, item);
    var audio = st && st.hideText ? audioProps(p, t) : null;
    if (!audio) return null;
    var clip = clipFor(p, st);
    var lines = DojoCommon.speechLines ? DojoCommon.speechLines(st) : [];
    if (!clip && !lines.length) return null;
    return html`<p class="qline" data-testid=${'play-missed-wrap-' + r.id}><span class="muted">${t('results.play')}</span> <${DojoCommon.Playback} audio=${audio} lines=${lines} clip=${clip} testid=${'play-missed-' + r.id} pid=${'m:' + r.id} /></p>`;
  }

  function givenLine(t, r) {
    if ((r.given === '' || r.given === undefined) && r.timedOut) return html`<span class="muted" data-testid="timed-out-label">${t('results.timed_out')}</span>`;
    return renderText(label(t, r.given));
  }

  function skippedItem(p, t, id) {
    var item = p.byId[id];
    return html`<li key=${id} data-testid=${'skipped-' + id} class="skipped">
      <p class="qtext">${item ? renderText(p.labelOf(item)) : id}</p>
      <p class="muted" data-testid="skipped-label">${t('results.skipped')}</p>
    </li>`;
  }

  function missedItem(p, t, r) {
    var item = p.byId[r.id];
    return html`<li key=${r.id} data-testid=${'missed-' + r.id}>
      <p class="qtext">${item ? renderText(p.labelOf(item)) : r.id}</p>
      <p class="pre"><span class="muted">${t('results.given')}:</span> ${givenLine(t, r)}</p>
      <p class="pre"><span class="muted">${t('session.expected')}</span> ${renderText(r.expected)}</p>
      ${playControl(p, t, item, r)}
    </li>`;
  }

  function stats(t, sum, vals) {
    return html`<section class="stats">
      <div class="stat" data-testid="score"><b>${vals.raw} / ${vals.total}</b><span>${t('results.score')}</span></div>
      <div class="stat" data-testid="percent"><b>${vals.pct}%</b><span>${t('results.percent')}</span></div>
      <div class="stat" data-testid="time"><b>${vals.clock}</b><span>${t('results.time')}</span></div>
    </section>`;
  }

  function statsHint(t, sum, exam) {
    var total = exam ? sum.total : sum.answered;
    var raw = exam ? sum.raw : sum.correct;
    return raw === 0 && total > 0 ? note('results-hint', t('results.hint')) : null;
  }

  function actions(p, t, isPlacement) {
    return html`<div class="row results-actions">
      ${!isPlacement ? html`<button type="button" class="btn big primary btn-again-session" data-testid="btn-again-session" onClick=${p.onAgain}>${t('results.again')}</button>` : null}
      <button type="button" class="btn big" data-testid="btn-home" onClick=${function () { p.go('home'); }}>${t('results.home')}</button>
    </div>`;
  }

  // Last exam result as JSON text: built in memory by the exam run and kept on the store only.
  function examResultText(result) {
    return JSON.stringify(result, null, 2);
  }

  function examResultFileName(result) {
    var day = String(result.takenAt || '').slice(0, 10) || new Date().toISOString().slice(0, 10);
    return 'exam-result-' + result.examId + '-' + day + '.json';
  }

  function downloadText(name, text) {
    var url = root.URL.createObjectURL(new root.Blob([text], { type: 'application/json' }));
    var anchor = root.document.createElement('a');
    anchor.href = url;
    anchor.download = name;
    root.document.body.appendChild(anchor);
    anchor.click();
    root.document.body.removeChild(anchor);
    root.URL.revokeObjectURL(url);
  }

  // Clipboard API first; a hidden textarea with execCommand where the API is missing.
  // The textarea is removed even when execCommand is absent or throws.
  function copyText(text) {
    if (root.navigator && root.navigator.clipboard) return root.navigator.clipboard.writeText(text);
    var area = root.document.createElement('textarea');
    area.value = text;
    root.document.body.appendChild(area);
    try {
      area.select();
      var ok = root.document.execCommand('copy');
      return ok ? Promise.resolve() : Promise.reject(new Error('copy command refused'));
    } finally {
      root.document.body.removeChild(area);
    }
  }

  // Download and Copy buttons for the exam finish screen; status is a short notice under them.
  class ExamResultActions extends Component {
    constructor(props) {
      super(props);
      this.state = { status: null };
    }

    download() {
      try {
        downloadText(examResultFileName(this.props.result), examResultText(this.props.result));
        this.setState({ status: 'examResult.downloaded' });
      } catch (err) {
        this.setState({ status: 'examResult.failed' });
      }
    }

    copy() {
      var self = this;
      try {
        copyText(examResultText(this.props.result)).then(function () {
          self.setState({ status: 'examResult.copied' });
        }, function () {
          self.setState({ status: 'examResult.failed' });
        });
      } catch {
        this.setState({ status: 'examResult.failed' });
      }
    }

    render(p, s) {
      var t = p.t;
      return html`<div class="row exam-result-actions">
        <button type="button" class="btn" data-testid="exam-result-download" onClick=${this.download.bind(this)}>${t('examResult.download')}</button>
        <button type="button" class="btn" data-testid="exam-result-copy" onClick=${this.copy.bind(this)}>${t('examResult.copy')}</button>
        ${s.status ? html`<p class="muted" role="status" data-testid="exam-result-status">${t(s.status)}</p>` : null}
      </div>`;
    }
  }

  // Exam-only nodes (all null outside exam): verdict, notes, parts table, short notice.
  function examNodes(t, sum, exam) {
    if (!exam) return { verdict: null, estimate: null, training: null, parts: null, note: null, short: null };
    return {
      verdict: examVerdict(t, sum),
      estimate: sum.estimate ? note('exam-estimate', t('results.estimate_note')) : null,
      training: sum.training ? note('exam-training', t('results.training')) : null,
      parts: sum.parts && sum.parts.length ? examParts(t, sum) : null,
      note: sum.note ? note('exam-note', sum.note) : null,
      short: sum.short && sum.short.length ? html`<p class="notice">${t('session.short')}</p>` : null
    };
  }

  // Missed-answers section builder bound to deps (itemLabel, dupeSet).
  function createMissed(deps) {
    var itemLabel = deps.itemLabel || function (it) { return it.prompt; };

    function labelFor(p, item) {
      var st = item.stimulus && p.stimuli ? p.stimuli.filter(function (s) { return s.id === item.stimulus; })[0] : null;
      return itemLabel(item, st, p.dupes);
    }

    function missedList(p0, t, sum, missed) {
      var ids = missed.map(function (r) { return r.id; }).concat(sum.skipped || []);
      var dupes = deps.dupeSet ? deps.dupeSet(ids.map(function (id) { return p0.byId[id] ? p0.byId[id].prompt : id; })) : {};
      var p = Object.assign({}, p0, { dupes: dupes });
      p.labelOf = function (item) { return labelFor(p, item); };
      return html`<ul class="missed" data-testid="missed">
        ${missed.map(function (r) { return missedItem(p, t, r); })}
        ${sum.skipped && sum.skipped.length > 0 ? sum.skipped.map(function (id) { return skippedItem(p, t, id); }) : null}
      </ul>`;
    }

    // Exam items never answered: not in review nor skipped. Practice has no fixed total, so 0.
    function unansweredOf(sum) {
      if (sum.mode !== 'exam') return 0;
      return Math.max(0, sum.total - sum.answered - (sum.skipped || []).length);
    }

    return function missedSection(p, t, sum, missed) {
      var unanswered = unansweredOf(sum);
      var none = missed.length === 0 && (!sum.skipped || sum.skipped.length === 0);
      return html`<section>
        <h2>${t('results.missed')}</h2>
        ${unanswered > 0 ? html`<p class="notice" data-testid="results-unanswered">${t('session.finish.unanswered', { n: unanswered })}</p>` : null}
        ${none && unanswered === 0 ? html`<p class="muted" data-testid="no-missed">${t('results.none')}</p>` : (none ? null : missedList(p, t, sum, missed))}
      </section>`;
    };
  }

  function create(deps) {
    var missedSection = createMissed(deps);

    function scoreStats(t, sum, exam) {
      var total = exam ? sum.total : sum.answered;
      var pct = exam ? deps.percent(sum.fraction) : deps.percent(total ? sum.correct / total : 0);
      return stats(t, sum, { raw: exam ? sum.raw : sum.correct, total: total, pct: pct, clock: deps.fmtClock(sum.durationMs) });
    }

    // Score stats, hint and missed list nodes (all null for placement).
    function scoreNodes(p, sum, exam, isPlacement) {
      if (isPlacement) return { stats: null, hint: null, missed: null };
      var missed = sum.review.filter(function (r) { return !r.correct; });
      return { stats: scoreStats(p.t, sum, exam), hint: statsHint(p.t, sum, exam), missed: missedSection(p, p.t, sum, missed) };
    }

    // Plain call: stateless tree. Mounted by preact (new Results): local state persists and onFail re-renders.
    function view(p0, local) {
      var p = Object.assign({}, p0, { local: local || { failed: false, played: {} } });
      var t = p.t;
      var sum = p.summary;
      var exam = sum.mode === 'exam';
      var isPlacement = sum.mode === 'placement';
      var x = examNodes(t, sum, exam);
      var s = scoreNodes(p, sum, exam, isPlacement);
      var fin = sum.finish && !exam && !isPlacement ? SessionFinish({ t: t, finish: sum.finish }) : null;
      return html`<main class="screen" data-testid="results">
        <header class="head"><h1>${t('results.title')}</h1></header>
        ${isPlacement ? html`<p class="banner good" data-testid="placement-result">${t('results.placement')}</p>` : null}
        ${isPlacement && sum.level ? html`<p data-testid="placement-level">${t('results.placement.level', { level: sum.level })}</p>` : null}
        ${x.verdict}
        ${x.estimate}
        ${x.training}
        ${s.stats}
        ${s.hint}
        ${fin}
        ${x.parts}
        ${x.note}
        ${x.short}
        ${s.missed}
        <${Notice} text=${p.notice} />
        ${exam && p.store && p.store.lastExamResult ? html`<${ExamResultActions} t=${t} result=${p.store.lastExamResult} />` : null}
        ${actions(p, t, isPlacement)}
      </main>`;
    }

    // preact calls a function component with its instance as `this`; a plain call has none.
    function Results(props) {
      var self = this;
      if (!self || typeof self.forceUpdate !== 'function') return view(props);
      if (!self.local) self.local = { failed: false, played: {}, rerender: function () { self.forceUpdate(); } };
      return view(props, self.local);
    }

    return { Results: Results };
  }

  var api = { create: create, SessionFinish: SessionFinish, ExamResultActions: ExamResultActions };
  if (typeof module === 'object' && module.exports) module.exports = api;
  root.DojoResults = api;
})(typeof self !== 'undefined' ? self : this);
