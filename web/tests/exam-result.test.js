'use strict';
const test = require('node:test');
const assert = require('node:assert');
const ExamResult = require('../session/exam-result.js');
const ExamRun = require('../session/exam-run.js');

const NOW = 1765965600000;
const SEED = String(NOW);

// Mock core: echoes the build input as an ExamResult record and records the calls.
function mockDojo(calls) {
  return {
    call(name, args) {
      calls.push({ name, args });
      return {
        v: 1,
        kind: 'exam-result',
        course: args.course,
        examId: args.examId,
        takenAt: args.takenAt,
        seed: String(args.seed),
        items: args.items,
      };
    },
  };
}

function ctxWith(calls, store) {
  return {
    now: () => NOW,
    today: () => '2026-12-17',
    course: { id: 'c', version: '1.0' },
    byId: { q1: { tags: ['grammar'] }, q2: { tags: ['vocab'] } },
    dojo: mockDojo(calls),
    store,
  };
}

function examSx(seed) {
  return {
    session: { id: 's1' },
    plan: {
      ids: ['q1', 'q2'],
      exam: { id: 'e1', passMark: 0.5, pass: { mode: 'percent' } },
      sections: [{ title: 'S1', start: 0, count: 2 }],
      seed,
    },
    graded: { q1: true },
  };
}

function progressStore(doc) {
  return {
    doc,
    update(fn) {
      fn(this.doc);
    },
  };
}

test('build_calls_examResultBuild_with_one_item_per_plan_id', () => {
  const calls = [];
  const ctx = ctxWith(calls, progressStore({}));
  const result = ExamResult.build(ctx, examSx(SEED), { raw: 1 });
  assert.equal(calls.length, 1);
  assert.equal(calls[0].name, 'examResultBuild');
  assert.equal(calls[0].args.items.length, 2);
  assert.deepEqual(calls[0].args.items[0], { id: 'q1', tags: ['grammar'], correct: true });
  assert.deepEqual(calls[0].args.items[1], { id: 'q2', tags: ['vocab'], correct: false });
  assert.equal(result.items.length, 2);
});

test('build_sends_seed_as_number_and_takenAt_as_iso_now', () => {
  const calls = [];
  const ctx = ctxWith(calls, progressStore({}));
  ExamResult.build(ctx, examSx(SEED), { raw: 1 });
  assert.equal(calls[0].args.seed, NOW);
  assert.equal(calls[0].args.takenAt, new Date(NOW).toISOString());
  assert.equal(calls[0].args.examId, 'e1');
});

test('build_result_has_v_1_kind_and_string_seed', () => {
  const calls = [];
  const ctx = ctxWith(calls, progressStore({}));
  const result = ExamResult.build(ctx, examSx(SEED), { raw: 1 });
  assert.equal(result.v, 1);
  assert.equal(result.kind, 'exam-result');
  assert.equal(result.seed, SEED);
});

test('build_without_plan_seed_returns_null_and_calls_nothing', () => {
  const calls = [];
  const ctx = ctxWith(calls, progressStore({}));
  assert.equal(ExamResult.build(ctx, examSx(undefined), { raw: 1 }), null);
  assert.equal(calls.length, 0);
});

test('build_without_scored_returns_null_and_calls_nothing', () => {
  const calls = [];
  const ctx = ctxWith(calls, progressStore({}));
  assert.equal(ExamResult.build(ctx, examSx(SEED), undefined), null);
  assert.equal(calls.length, 0);
});

test('build_without_course_id_returns_null_and_calls_nothing', () => {
  const calls = [];
  const ctx = ctxWith(calls, progressStore({}));
  ctx.course = {};
  assert.equal(ExamResult.build(ctx, examSx(SEED), { raw: 1 }), null);
  assert.equal(calls.length, 0);
});

test('storeExam_sets_lastExamResult_on_the_store_object', () => {
  const calls = [];
  const store = progressStore({});
  const ctx = ctxWith(calls, store);
  const run = ExamRun.create(ctx, examSx(SEED));
  run.storeExam({ raw: 1, total: 2, fraction: 0.5, pass: false, parts: [] }, false);
  assert.equal(store.lastExamResult.kind, 'exam-result');
  assert.equal(store.lastExamResult.items.length, 2);
});

test('storeExam_leaves_progress_doc_unchanged_except_the_exams_entry', () => {
  const calls = [];
  const doc = { items: { q1: { seen: 1 } } };
  const store = progressStore(doc);
  const ctx = ctxWith(calls, store);
  const run = ExamRun.create(ctx, examSx(SEED));
  run.storeExam({ raw: 1, total: 2, fraction: 0.5, pass: false }, false);
  assert.deepEqual(Object.keys(doc).sort(), ['exams', 'items']);
  assert.deepEqual(doc.items, { q1: { seen: 1 } });
  assert.equal(doc.lastExamResult, undefined);
  assert.equal(Object.keys(doc.exams).length, 1);
});

test('storeExam_without_plan_seed_leaves_lastExamResult_unset', () => {
  const calls = [];
  const store = progressStore({});
  const ctx = ctxWith(calls, store);
  const run = ExamRun.create(ctx, examSx(undefined));
  run.storeExam({ raw: 1, total: 2, fraction: 0.5, pass: false }, false);
  assert.equal('lastExamResult' in store, false);
});

test('storeExam_in_non_exam_session_leaves_lastExamResult_unset', () => {
  const calls = [];
  const store = progressStore({});
  const ctx = ctxWith(calls, store);
  const sx = examSx(SEED);
  delete sx.plan.exam;
  const run = ExamRun.create(ctx, sx);
  run.storeExam({ raw: 1, total: 2, fraction: 0.5, pass: false }, false);
  assert.equal('lastExamResult' in store, false);
  assert.equal(calls.length, 0);
});
