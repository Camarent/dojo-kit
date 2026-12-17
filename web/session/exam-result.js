/* session/exam-result.js — builds the stored exam result record of a finished exam session.
 * Exports DojoSessionExamResult: build(ctx, sx, scored) -> ExamResult from the core, or null when there is no scored attempt, the plan has no sampler seed or the course has no id.
 */
(function (root) {
  'use strict';

  // Mirrors the core DEFAULT_PASS_MARK, used when the exam sets no passMark.
  var DEFAULT_PASS_MARK = 0.6;

  function resultItems(ctx, sx) {
    return sx.plan.ids.map(function (id) {
      var item = ctx.byId[id] || {};
      // Exam sessions record no per-item response time, so no ms field.
      return { id: id, tags: (item.tags || []).slice(), correct: sx.graded[id] === true };
    });
  }

  // Same pass mode rule as the core resolve_mode: the explicit pass mode, else points when the exam has scoring parts.
  function passMode(exam) {
    if (exam.pass && exam.pass.mode) return exam.pass.mode;
    return exam.scoring && exam.scoring.length ? 'points' : 'percent';
  }

  function resultInput(ctx, sx) {
    var exam = sx.plan.exam;
    var input = {
      course: { id: ctx.course.id, version: ctx.course.version },
      examId: exam.id,
      takenAt: new Date(ctx.now()).toISOString(),
      seed: Number(sx.plan.seed),
      items: resultItems(ctx, sx),
      sectionRanges: sx.plan.sections,
      scoringParts: exam.scoring || [],
      passMark: typeof exam.passMark === 'number' ? exam.passMark : DEFAULT_PASS_MARK,
      passMode: passMode(exam),
      scaled: !!exam.pass && exam.pass.scaled === true
    };
    if (typeof exam.passPoints === 'number') input.passPoints = exam.passPoints;
    return input;
  }

  // scored is the attempt score storeExam computed; no record is built without one.
  // The core derives raw and pass from the items, so scored is not sent to the core.
  function build(ctx, sx, scored) {
    if (!scored || typeof scored !== 'object') return null;
    // The sampler seed is a string in the plan; a resumed exam plan has none, so no record is built.
    // The core ExamResult needs a course id; a course without one (bare test content) gets no record either.
    if (typeof sx.plan.seed !== 'string') return null;
    if (!sx.plan.exam) return null;
    if (!ctx.course || typeof ctx.course.id !== 'string') return null;
    return ctx.dojo.call('examResultBuild', resultInput(ctx, sx));
  }

  var api = { build: build };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.DojoSessionExamResult = api;
})(typeof self !== 'undefined' ? self : this);
