'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { mount, find } = require('./app-harness.js');
const { loadContent, ROOT } = require('./fixtures.js');

// The downloaded exam-result text is pinned byte-for-byte to this committed fixture. The
// existing Rust test validator (crates/dojo-cli/tests/schema_check/mod.rs `validate`, used by
// crates/dojo-cli/tests/exam_result_schema.rs) checks that fixture against the committed
// schema/exam-result.schema.json, so the download is validated by the repo's own validator.
const RESULT_FIXTURE = path.join(ROOT, 'crates', 'dojo-cli', 'tests', 'fixtures', 'exam-result', 'e2e-download.json');

// Answers the exam questions in the app harness, finishes the exam, opens the results screen
// and clicks Download. The download globals are recorded on the sandbox.
async function runExamToDownload() {
  const content = loadContent();
  const downloads = { blobs: [], clicks: [] };
  const m = await mount({
    course: content.course,
    items: content.items,
    setup(sb) {
      sb.Blob = function (parts, opts) { downloads.blobs.push({ parts, type: opts.type }); };
      sb.URL = { createObjectURL() { return 'blob:exam-result'; }, revokeObjectURL() {} };
      sb.document = {
        body: { appendChild() {}, removeChild() {} },
        createElement() { return { click() { downloads.clicks.push(this.download); } }; },
      };
    },
  });
  const s = m.engine.start('exam', { examId: 'default' });
  for (let i = 0; i < s.total; i++) {
    const cur = s.current();
    s.answer(cur.item.type === 'choice' ? { index: cur.item.answer } : { text: cur.item.answers[0] });
    s.next();
  }
  const summary = s.finish();
  assert.ok(!summary.error, 'exam finished without error');
  m.app.endSession(summary);
  const actions = m.screen(m.sb.DojoResults.ExamResultActions);
  find(actions.view(), 'exam-result-download').props.onClick();
  assert.strictEqual(downloads.clicks.length, 1, 'one download anchor clicked');
  assert.strictEqual(downloads.blobs.length, 1, 'one blob built');
  return { m, content, summary, text: downloads.blobs[0].parts[0] };
}

test('exam_run_download_parses_and_score_equals_finish_summary', async () => {
  const { m, summary, text } = await runExamToDownload();
  const doc = JSON.parse(text);
  assert.strictEqual(doc.v, 1);
  assert.strictEqual(doc.kind, 'exam-result');
  assert.deepStrictEqual(doc, m.store.lastExamResult, 'download carries the stored result');
  assert.strictEqual(doc.score.raw, summary.raw);
  assert.strictEqual(doc.score.fraction, summary.fraction);
  assert.strictEqual(doc.score.pass, summary.pass);
  assert.strictEqual(text, fs.readFileSync(RESULT_FIXTURE, 'utf8'), 'download matches the fixture the Rust schema test validates against the committed schema');
});

test('exam_result_seed_resamples_to_the_same_item_ids', async () => {
  const { m, content, text } = await runExamToDownload();
  const doc = JSON.parse(text);
  const examOnlyUnits = content.course.units.filter((u) => u.examOnly).map((u) => u.id);
  // Same candidate list the exam sampler builds: active items, self-rated cards left out.
  const candidates = content.items
    .filter((it) => it.status !== 'retired' && it.type !== 'card')
    .map((it) => ({ id: it.id, unit: it.unit, tags: it.tags || [], type: it.type, stimulus: null, examOnly: examOnlyUnits.includes(it.unit) }));
  const sampled = m.app.props.dojo.call('sample', { candidates, sections: content.course.exam.sections, seed: doc.seed });
  assert.deepStrictEqual(sampled.ids, doc.items.map((i) => i.id));
});

test('exam_run_progress_doc_has_no_reset_at', async () => {
  const { m } = await runExamToDownload();
  assert.ok(!JSON.stringify(m.doc).includes('resetAt'), 'progress doc carries no resetAt');
});
