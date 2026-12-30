export const meta = {
  name: 'great-build',
  description: 'Builders for the great works of the two metropolises, each by a written brief (the names in args are started)',
  phases: [{ title: 'Build', detail: 'one builder for every name in args, each with files of their own' }],
}
const S = '/tmp/claude-0/s/988394540130/scratchpad'
phase('Build')
const want = Array.isArray(args) ? args : []
if (!want.length) { log('nobody named'); return [] }
const out = await parallel(want.map(n => () => agent(`
Your name for copy, takein, handin, tb and lb is '${n}'. S = ${S}.
Read first, whole, and in this order: ${S}/notes/metro/briefs/common.md (what holds for everybody who builds the great works; it is BINDING, and it says what else you have to read), then your own brief: ${S}/notes/metro/briefs/${n}.md. If ${S}/notes/diary_${n}.md exists already, somebody has begun with this before you and was stopped: go on from there, with their copy ${S}/copy/${n} ('git status' first, then takein), and do not begin anew what is finished.
Then build it, all of it, in the order the brief gives, until it is finished and proved.
`, { label: n, phase: 'Build' }).then(r => ({ key: n, report: r }))))
return out.filter(Boolean)
