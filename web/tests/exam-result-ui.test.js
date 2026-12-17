'use strict';
const test = require('node:test');
const assert = require('node:assert');
const { loadBundle } = require('./load-bundle.js');

const RESULT = { v: 1, kind: 'exam-result', course: { id: 'c' }, examId: 'm1', takenAt: '2025-10-09T10:00:00.000Z', items: [{ id: 'q1', correct: true }] };
const EXAM_SUMMARY = { mode: 'exam', total: 1, answered: 1, correct: 1, raw: 1, fraction: 1, durationMs: 1000, review: [], skipped: [] };

// Loads the Results bundle into a fresh sandbox; `extra` adds browser globals the download and copy code reads.
function loadResults(extra) {
  const sb = Object.assign({ console, setTimeout }, extra || {});
  loadBundle(sb, { only: ['vendor/preact.min.js', 'vendor/htm.umd.js', 'ui/common.js', 'ui/results.js'] });
  return sb;
}

function Results(sb) {
  const deps = { percent: (f) => Math.round(f * 100) + '%', fmtClock: () => '0:01', itemLabel: (it) => it.prompt };
  return sb.DojoResults.create(deps).Results;
}

// Finds the first vnode in a tree whose type is `type` (components are not expanded).
function findType(n, type) {
  if (Array.isArray(n)) { for (const c of n) { const r = findType(c, type); if (r) return r; } return null; }
  if (!n || typeof n !== 'object' || !n.props) return null;
  if (n.type === type) return n;
  return findType(n.props.children, type);
}

function findId(n, id) {
  if (Array.isArray(n)) { for (const c of n) { const r = findId(c, id); if (r) return r; } return null; }
  if (!n || typeof n !== 'object' || !n.props) return null;
  if (n.props['data-testid'] === id) return n;
  return findId(n.props.children, id);
}

function resultsProps(summary, store) {
  return { t: (k) => k, summary, byId: {}, stimuli: [], win: {}, store, engine: {}, lang: 'en', onAgain() {}, go() {}, isPlacement: false, notice: null };
}

// Mounts the actions component as a plain instance: its render tree is read directly.
// setState is synchronous, as in the app harness, so status assertions see the update.
function actionsInstance(sb, result) {
  const ExamResultActions = sb.DojoResults.ExamResultActions;
  const inst = new ExamResultActions({ t: (k) => k, result });
  inst.state = { status: null };
  inst.setState = function (p) { this.state = Object.assign({}, this.state, typeof p === 'function' ? p(this.state) : p); };
  return { inst, tree: () => inst.render(inst.props, inst.state) };
}

// Fake document for the textarea fallback: tracks appended nodes and execCommand calls.
// behavior: 'ok' resolves, 'refuse' returns false, 'throw' raises (execCommand missing/broken).
function fallbackDoc(behavior) {
  const doc = { appended: [], commands: [] };
  doc.body = {
    appendChild(n) { doc.appended.push(n); },
    removeChild(n) { const i = doc.appended.indexOf(n); if (i >= 0) doc.appended.splice(i, 1); },
  };
  doc.createElement = function () { return { value: '', select() { this.selected = true; } }; };
  doc.execCommand = function (cmd) {
    doc.commands.push(cmd);
    if (behavior === 'throw') throw new Error('execCommand unavailable');
    return behavior !== 'refuse';
  };
  return doc;
}

test('exam_result_actions_shown_after_exam_with_last_result', () => {
  const sb = loadResults();
  const tree = Results(sb)(resultsProps(EXAM_SUMMARY, { lastExamResult: RESULT }));
  assert.ok(findType(tree, sb.DojoResults.ExamResultActions), 'actions rendered on the exam finish screen');
});

test('exam_result_actions_hidden_in_daily_mode_even_with_stored_result', () => {
  const sb = loadResults();
  const daily = Object.assign({}, EXAM_SUMMARY, { mode: 'practice' });
  const tree = Results(sb)(resultsProps(daily, { lastExamResult: RESULT }));
  assert.strictEqual(findType(tree, sb.DojoResults.ExamResultActions), null, 'no actions outside an exam');
});

test('exam_result_actions_hidden_when_no_result_on_store', () => {
  const sb = loadResults();
  const tree = Results(sb)(resultsProps(EXAM_SUMMARY, {}));
  assert.strictEqual(findType(tree, sb.DojoResults.ExamResultActions), null, 'no actions without lastExamResult');
});

test('copy_writes_exact_result_json_text_to_clipboard', async () => {
  const written = [];
  const sb = loadResults({ navigator: { clipboard: { writeText: async (text) => { written.push(text); } } } });
  const { tree } = actionsInstance(sb, RESULT);
  findId(tree(), 'exam-result-copy').props.onClick();
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepStrictEqual(written, [JSON.stringify(RESULT, null, 2)]);
});

test('download_names_file_after_exam_and_date_and_carries_result_json', () => {
  const clicked = [];
  const blobs = [];
  const sb = loadResults({
    Blob: function (parts, opts) { blobs.push({ parts, type: opts.type }); },
    URL: { createObjectURL() { return 'blob:test'; }, revokeObjectURL() {} },
    document: {
      body: { appendChild() {}, removeChild() {} },
      createElement() { return { click() { clicked.push({ download: this.download, href: this.href }); } }; },
    },
  });
  const { tree } = actionsInstance(sb, RESULT);
  findId(tree(), 'exam-result-download').props.onClick();
  assert.strictEqual(clicked.length, 1, 'one anchor clicked');
  assert.strictEqual(clicked[0].download, 'exam-result-m1-2025-10-09.json');
  assert.strictEqual(clicked[0].href, 'blob:test');
  assert.strictEqual(blobs.length, 1, 'one blob built');
  assert.strictEqual(blobs[0].parts[0], JSON.stringify(RESULT, null, 2));
  assert.strictEqual(blobs[0].type, 'application/json');
});

test('actions_render_download_and_copy_buttons_with_i18n_labels', () => {
  const sb = loadResults();
  const { tree } = actionsInstance(sb, RESULT);
  assert.ok(findId(tree(), 'exam-result-download'), 'download button');
  assert.ok(findId(tree(), 'exam-result-copy'), 'copy button');
});

test('copy_falls_back_to_textarea_execCommand_and_shows_copied_status_without_clipboard_api', async () => {
  const doc = fallbackDoc('ok');
  const sb = loadResults({ navigator: {}, document: doc });
  const { inst, tree } = actionsInstance(sb, RESULT);
  findId(tree(), 'exam-result-copy').props.onClick();
  await new Promise((resolve) => setImmediate(resolve));
  assert.deepStrictEqual(doc.commands, ['copy'], 'execCommand copy used');
  assert.strictEqual(doc.appended.length, 0, 'textarea removed after copy');
  assert.strictEqual(inst.state.status, 'examResult.copied');
  const status = findId(tree(), 'exam-result-status');
  assert.ok(status, 'status node shown');
  assert.strictEqual(status.props.children, 'examResult.copied');
});

test('copy_shows_failed_status_and_removes_textarea_when_exec_command_throws', async () => {
  const doc = fallbackDoc('throw');
  const sb = loadResults({ navigator: {}, document: doc });
  const { inst, tree } = actionsInstance(sb, RESULT);
  findId(tree(), 'exam-result-copy').props.onClick();
  await new Promise((resolve) => setImmediate(resolve));
  assert.strictEqual(doc.appended.length, 0, 'textarea removed even when execCommand throws');
  assert.strictEqual(inst.state.status, 'examResult.failed');
  assert.ok(findId(tree(), 'exam-result-status'), 'failed status shown');
});

test('download_shows_downloaded_status_after_click', () => {
  const sb = loadResults({
    Blob: function () {},
    URL: { createObjectURL() { return 'blob:test'; }, revokeObjectURL() {} },
    document: {
      body: { appendChild() {}, removeChild() {} },
      createElement() { return { click() {} }; },
    },
  });
  const { inst, tree } = actionsInstance(sb, RESULT);
  findId(tree(), 'exam-result-download').props.onClick();
  assert.strictEqual(inst.state.status, 'examResult.downloaded');
  const status = findId(tree(), 'exam-result-status');
  assert.ok(status, 'status node shown');
  assert.strictEqual(status.props.children, 'examResult.downloaded');
});
