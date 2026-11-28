// "Will it compile?" (/play/): the puzzle pool, and how a day's five are chosen.
//
// The pool is built at build time from the extract data only, so every program and every
// result is from a real run: lesson gotchas, the Rust snippets a lesson page shows, FAQ
// programs that do not compile, std-only guide gotchas, the checkpoint questions, and the
// programs written for the game that compile and then panic (guides/play-panics: no page
// shows them; guides/play-panics/topics.yaml names the lesson that teaches each one). A
// program gets in when it stands alone (one file, `fn main`, std only, default build, at most
// MAX_LINES lines), its outcome is one of the three the game asks about, its output does not
// vary between runs, and no comment in it says what happens.
//
// Each program has an estimated difficulty (difficulty(), weights in DIFFICULTY): a score from
// what the data says about it, not from how players do. A day's five are asked easiest first.
//
// The second half (dayNumber, dailyPicks) is plain code with no imports, so the page's
// script can use it in the browser: the date decides the five, not the build.
//
// buildPool takes its data from the page (play.astro), which reads it with import.meta.glob
// and getCollection: that keeps this module importable from the browser bundle.

export type Outcome = 'compiles' | 'fails' | 'panics'
export const OUTCOMES: Outcome[] = ['compiles', 'fails', 'panics']

export type Puzzle = {
  /** Stable: a hash of the code. */
  id: string
  /** The code, with a palette marker (U+E000 + index into Pool.palette) before each coloured run. */
  hl: string
  outcome: Outcome
  /** The real compiler error (fails), or what the program printed (compiles, panics). */
  text: string
  /** The command the text came from, as the source page shows it. */
  cmd: string
  /** The file name the source page shows. */
  file: string
  /** The first error code, when the error has one. */
  code?: string
  /** One sentence on why, as HTML, from the source page's data. */
  why?: string
  /** Where the program is on the site. */
  from: { title: string; href: string; kind: 'gotcha' | 'snippet' | 'faq' | 'checkpoint' | 'game' }
  /** The error code's own page, when it has one. */
  errorPage?: string
  /** Estimated difficulty (see DIFFICULTY): higher is harder. */
  d: number
  /** A gotcha: what the same code does in each language the page compares, as HTML, by language key. */
  langs?: Record<string, string>
  /** A gotcha's fixed program and its real output. */
  fix?: { code: string; out?: string; cmd?: string; file?: string }
  /** The error note's usual fix, as HTML (when there is no fixed program). */
  usually?: string
}
/** Each colour as [dark, light, italic?]: the same colours Expressive Code gives the site's code panels. */
export type Pool = { palette: [string, string, 1?][]; puzzles: Puzzle[] }

export const MAX_LINES = 16

/**
 * The difficulty estimate's weights, all in one place. A program's score is `base`, plus
 * `line` per non-blank line, plus whichever of the rest apply (see difficulty()):
 * - plainError: an error most languages also give (an unknown name, mismatched types, the
 *   wrong number of arguments, a syntax error): easy to call.
 * - borrowError: the borrow checker's errors (moves, aliasing, lifetimes): Rust's own rules.
 * - runsElsewhere: a gotcha, times the share of the compared languages that run it fine.
 * - risky: a program that compiles although it has things that look risky (`&mut`, a borrow
 *   then a change, shadowing, `move` closures, lifetimes, trait bounds, `impl Trait`, Rc or
 *   RefCell), per kind, at most riskyMax of them.
 * - obviousPanic / subtlePanic: a panic most readers see coming (an index past the end,
 *   unwrap on None, an assert) or one that needs Rust's rules (overflow in a debug build,
 *   RefCell, a byte index inside a character, a zero step or divisor, try_unwrap, a
 *   checked_* or digit conversion that returned None).
 */
export const DIFFICULTY = {
  base: 3,
  line: 0.15,
  plainError: -2,
  borrowError: 2,
  runsElsewhere: 2.5,
  risky: 0.7,
  riskyMax: 4,
  obviousPanic: -1.5,
  subtlePanic: 2,
}
/** What each of a day's five is called, in the order they are asked. */
export const LEVELS = ['Warm-up', 'Easy', 'Medium', 'Tricky', 'Hard']
const MARK = 0xe000
export const plainCode = (hl: string) => hl.replace(/[-]/g, '')

// ---------------------------------------------------------------- choosing the day's five

/** Puzzle #1 is this day (UTC). */
export const LAUNCH = Date.UTC(2026, 10, 28)
export const PER_DAY = 5
const DAY_MS = 86_400_000

/** The puzzle number for a moment: days since launch, counting the launch day as #1. */
export const dayNumber = (now: number = Date.now()) => {
  const d = new Date(now)
  return Math.max(1, Math.floor((Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate()) - LAUNCH) / DAY_MS) + 1)
}
/** When the next puzzle starts (UTC midnight), in ms since the epoch. */
export const nextDayAt = (now: number = Date.now()) => {
  const d = new Date(now)
  return Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() + 1)
}

/** FNV-1a, 32 bits: a short stable hash for ids and seeds. */
export function hash(s: string): number {
  let h = 0x811c9dc5
  for (let i = 0; i < s.length; i++) {
    h ^= s.charCodeAt(i)
    h = Math.imul(h, 0x01000193)
  }
  return h >>> 0
}
/** A small seeded PRNG (mulberry32): the same seed gives everyone the same sequence. */
export function rng(seed: number) {
  let a = seed >>> 0
  return () => {
    a = (a + 0x6d2b79f5) >>> 0
    let t = a
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}
export function shuffle<T>(xs: T[], rand: () => number): T[] {
  const a = [...xs]
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(rand() * (i + 1))
    ;[a[i], a[j]] = [a[j], a[i]]
  }
  return a
}

// The pool has far more "won't compile" programs than panics, so a day is not a random five:
// it has one of each outcome, and two more drawn with these weights.
const EXTRA_WEIGHT: Record<Outcome, number> = { compiles: 0.46, fails: 0.46, panics: 0.08 }

/** How many of each outcome day `n` asks about. */
function dayCounts(n: number, have: Record<Outcome, number>): Record<Outcome, number> {
  const rand = rng(hash(`lr-play:counts:${n}`))
  const live = OUTCOMES.filter(o => have[o] > 0)
  const counts: Record<Outcome, number> = { compiles: 0, fails: 0, panics: 0 }
  for (const o of live.slice(0, PER_DAY)) counts[o]++
  let left = PER_DAY - live.slice(0, PER_DAY).length
  const total = live.reduce((t, o) => t + EXTRA_WEIGHT[o], 0)
  while (left-- > 0 && live.length) {
    let r = rand() * total
    const o = live.find(o => (r -= EXTRA_WEIGHT[o]) < 0) ?? live[live.length - 1]
    counts[o]++
  }
  return counts
}

/** How many of the next unused programs in a deck a slot may choose from. */
const WINDOW = 8

/**
 * The ids of day `n`'s puzzles, easiest first. Each outcome has a fixed deck (its puzzles
 * ordered by a hash of their ids), and the days take from the decks in turn, so nobody sees a
 * program twice until a deck has gone round; each round reorders the deck.
 *
 * The five slots of a day aim at rising difficulty (TARGET: a place in the outcome's own
 * ranking, from easy to hard). A slot takes, of the next WINDOW unused programs in its deck,
 * the one nearest its target, so the decks still go round without repeats, and the day still
 * has one of each outcome. The price: a day depends on every day before it (they are replayed
 * from day 1), so adding a program to the site can change later days' choices, not just the
 * order around it. The five are then asked in order of their scores.
 */
export function dailyPicks(ids: Record<Outcome, string[]>, n: number, score: Record<string, number>): string[] {
  const have = { compiles: ids.compiles.length, fails: ids.fails.length, panics: ids.panics.length }
  const byScore = (a: string, b: string) => (score[a] ?? 0) - (score[b] ?? 0) || (a < b ? -1 : a > b ? 1 : 0)
  // Each program's place in its outcome's ranking, 0 (easiest) to 1 (hardest).
  const place = new Map<string, number>()
  for (const o of OUTCOMES) {
    const ranked = [...ids[o]].sort(byScore)
    ranked.forEach((id, i) => place.set(id, ranked.length > 1 ? i / (ranked.length - 1) : 0.5))
  }
  const TARGET = Array.from({ length: PER_DAY }, (_, i) => (i + 0.5) / PER_DAY)
  const deck = (o: Outcome, round: number) => {
    const key = `${o}:${round}`
    return [...ids[o]].sort((a, b) => hash(`${key}:${a}`) - hash(`${key}:${b}`) || (a < b ? -1 : 1))
  }
  const state = Object.fromEntries(OUTCOMES.map(o => [o, { round: 0, left: [] as string[] }])) as Record<Outcome, { round: number; left: string[] }>
  let picks: string[] = []
  for (let d = 1; d <= n; d++) {
    const c = dayCounts(d, have)
    const slots = shuffle(OUTCOMES.flatMap(o => Array<Outcome>(c[o]).fill(o)), rng(hash(`lr-play:slots:${d}`)))
    const day: string[] = []
    slots.forEach((o, i) => {
      const st = state[o]
      if (!st.left.length) st.left = deck(o, st.round++)
      // (A small deck can start a new round mid-day: skip what the day already has.)
      let best = -1
      for (let k = 0; k < Math.min(WINDOW, st.left.length); k++) {
        if (day.includes(st.left[k])) continue
        if (best < 0 || Math.abs(place.get(st.left[k])! - TARGET[i]) < Math.abs(place.get(st.left[best])! - TARGET[i])) best = k
      }
      day.push(st.left.splice(Math.max(best, 0), 1)[0])
    })
    if (d === n) picks = day
  }
  return picks.sort(byScore)
}

// ---------------------------------------------------------------- building the pool (build time)

export type PoolInput = {
  /** Lesson data (src/data/lessons/<id>.json), in course order. */
  lessons: any[]
  /** Each lesson's lesson.mdx source, by lesson id. */
  lessonMdx: Record<string, string | undefined>
  /** Guide data (src/data/guides/<id>.json, not the .runs.json files). */
  guides: any[]
  /** The docs collection: id, title and raw body of each page. */
  docs: { id: string; title: string; body?: string }[]
  /** The plain-language error notes (src/lib/error-notes.ts). */
  notes: Record<string, { means: string }>
  errorPage: (code: string | undefined) => string | undefined
  /** Inline Markdown to HTML (src/lib/md.ts). */
  inline: (s: string) => string
  /** Markdown to plain text, for heading slugs (src/lib/md.ts). */
  plain: (s: string) => string
  /** guides/play-panics/topics.yaml as text: `pNN: /learn/<lesson>/#<heading>` per line. */
  playTopics?: string
  /** src/lib/play-explanations.ts: a "why" for puzzles whose data has none, by puzzle id. */
  explanations?: Record<string, string>
}
export type Excluded = { where: string; why: string }
export type BuildResult = Pool & { excluded: Excluded[]; stripped: Excluded[] }

type Candidate = Omit<Puzzle, 'id' | 'hl' | 'errorPage' | 'd' | 'langs' | 'fix' | 'usually'> & {
  code0: string; where: string
  /** A gotcha's data: what each language does, and the fix. */
  gotcha?: { langs?: Record<string, { status?: string; says?: string }>; fixed?: { code?: string; out?: string; cmd?: string; name?: string; lang?: string } }
}

const PLAIN_ERRORS = new Set(['E0425', 'E0308', 'E0061', 'E0433', 'E0412', 'E0599', 'E0423', 'E0432'])
const BORROW_ERRORS = new Set(['E0382', 'E0499', 'E0502', 'E0505', 'E0506', 'E0507', 'E0597', 'E0716', 'E0373', 'E0596', 'E0503', 'E0106', 'E0515'])
/** Things in a program that look risky to a reader new to Rust, one point each when it compiles anyway. */
const RISKY: ((code: string) => boolean)[] = [
  c => /&mut\b/.test(c),
  c => /&\w/.test(c) && /\.(push|insert|remove|clear|pop|extend|retain|sort)\w*\(|\+=|-=/.test(c),
  c => { const names = [...c.matchAll(/\blet\s+(?:mut\s+)?([a-z_]\w*)/g)].map(m => m[1]); return names.length !== new Set(names).size },
  c => /\bmove\s*\|/.test(c),
  c => /[<&]'[a-z_]\w*\b(?!')/.test(c),
  c => /\b(?:fn|impl|struct|enum)\b[^{;]*<[^>]*\b[A-Z]\w*\s*:/.test(c) || /\bwhere\b/.test(c),
  c => /(?:->|\(|,|:)\s*impl\s+[A-Z]/.test(c),
  c => /\b(?:Rc|RefCell|Cell|Arc|Mutex|Box<dyn)\b/.test(c),
]
const OBVIOUS_PANIC = /index out of bounds|called `Option::unwrap\(\)` on a `None` value|^assertion|explicit panic|no entry found for key/
/** Calls whose None or Err needs Rust's rules to see coming (a checked_* result, a digit conversion, ...). */
const SUBTLE_CALL = /\b(?:checked_\w+|from_digit|to_digit|NonZero\w*|try_unwrap|step_by|try_from|from_utf8|borrow_mut)\b/
const SUBTLE_PANIC = /overflow|RefCell|char boundary|step != 0|chunk size|divide by zero|divisor of zero|is not a char boundary|unreachable|mid > len|NegOverflow|TryFromIntError/

/** The estimated difficulty of a program (see DIFFICULTY), rounded to a tenth. */
export function difficulty(p: { outcome: Outcome; code: string; text: string; errorCode?: string; langs?: Record<string, { status?: string }> }): number {
  const W = DIFFICULTY
  let d = W.base + W.line * p.code.split('\n').filter(l => l.trim()).length
  if (p.outcome === 'fails') {
    if (!p.errorCode || PLAIN_ERRORS.has(p.errorCode)) d += W.plainError
    if (p.errorCode && BORROW_ERRORS.has(p.errorCode)) d += W.borrowError
    const ls = Object.values(p.langs ?? {}).filter(l => l.status)
    if (ls.length) d += W.runsElsewhere * (ls.filter(l => l.status === 'runs').length / ls.length)
  } else if (p.outcome === 'compiles') {
    d += W.risky * Math.min(W.riskyMax, RISKY.filter(f => f(p.code)).length)
  } else {
    const lines = p.text.split('\n')
    const msg = lines[lines.findIndex(l => /panicked at /.test(l)) + 1] ?? ''
    if (SUBTLE_PANIC.test(msg) || SUBTLE_CALL.test(p.code)) d += W.subtlePanic
    else if (OBVIOUS_PANIC.test(msg)) d += W.obviousPanic
  }
  return Math.round(d * 10) / 10
}

/** Comment text that says what happens, which would give the answer away. */
const GIVEAWAY = /\b(errors?|E0\d{3}|compil\w*|won'?t|doesn'?t|does not|cannot|can'?t|not allowed|refuse[sd]?|reject\w*|illegal|invalid|panic\w*|crash\w*|abort\w*|overflow\w*|fails?|failed|ok|fine|works?|wrong|bug|boom|not shown|never shown|backs?|checked|still|unreachable|never runs?|UB|undefined)\b|[✓✗]/i

/** First segments of a path that need no crate (`std::`, a primitive's `i32::MAX`, ...). */
const STD_ROOTS = new Set(['std', 'core', 'alloc', 'rustfmt', 'clippy', 'self', 'super', 'crate', 'Self',
  'i8', 'i16', 'i32', 'i64', 'i128', 'isize', 'u8', 'u16', 'u32', 'u64', 'u128', 'usize', 'f32', 'f64', 'char', 'str', 'bool'])

type Comment = { line: number; col: number; text: string; trailing: boolean; block: boolean }

/**
 * The comments in a Rust file, found by a small lexer that knows strings, raw strings, char
 * literals and lifetimes, so a `//` inside "https://..." is not a comment. Also reports
 * whether every string closed (if not, nothing is stripped from the file).
 */
function lexComments(code: string): { comments: Comment[]; ok: boolean } {
  const starts = [0]
  for (let k = 0; k < code.length; k++) if (code[k] === '\n') starts.push(k + 1)
  const lineOf = (pos: number) => { let l = 0; while (l + 1 < starts.length && starts[l + 1] <= pos) l++; return l }
  const comment = (from: number, to: number, block: boolean) => {
    const line = lineOf(from)
    comments.push({ line, col: from - starts[line], text: code.slice(from, to), trailing: code.slice(starts[line], from).trim().length > 0, block })
  }
  const comments: Comment[] = []
  const n = code.length
  let i = 0
  while (i < n) {
    const c = code[i]
    if (c === '/' && code[i + 1] === '/') {
      const nl = code.indexOf('\n', i)
      const end = nl === -1 ? n : nl
      comment(i, end, false)
      i = end
      continue
    }
    if (c === '/' && code[i + 1] === '*') {
      let depth = 1, j = i + 2
      while (j < n && depth > 0) {
        if (code[j] === '/' && code[j + 1] === '*') { depth++; j += 2 }
        else if (code[j] === '*' && code[j + 1] === '/') { depth--; j += 2 }
        else j++
      }
      if (depth > 0) return { comments, ok: false }
      comment(i, j, true)
      i = j
      continue
    }
    // Raw strings: r"..", r#".."#, br#".."#.
    const raw = /[\w]/.test(code[i - 1] ?? '') ? null : code.slice(i, i + 64).match(/^b?r(#*)"/)
    if (raw) {
      const close = '"' + raw[1]
      const end = code.indexOf(close, i + raw[0].length)
      if (end === -1) return { comments, ok: false }
      i = end + close.length
      continue
    }
    if (c === '"') {
      let j = i + 1
      while (j < n && code[j] !== '"') j += code[j] === '\\' ? 2 : 1
      if (j >= n) return { comments, ok: false }
      i = j + 1
      continue
    }
    if (c === "'") {
      // A char literal ('a', '\n', '\u{301}', 'é') or a lifetime or label ('a, 'static).
      if (code[i + 1] === '\\') {
        const end = code.indexOf("'", i + 3)
        if (end === -1) return { comments, ok: false }
        i = end + 1
        continue
      }
      const cp = code.codePointAt(i + 1)
      const w = cp !== undefined && cp > 0xffff ? 2 : 1
      if (code[i + 1 + w] === "'") { i += 2 + w; continue }
      i++
      while (i < n && /\w/.test(code[i])) i++
      continue
    }
    i++
  }
  return { comments, ok: true }
}

/** Lines of the main file that a compiler error quotes, by their 1-based number. */
function quotedLines(error: string, file: string): Map<number, string> {
  const quoted = new Map<number, string>()
  let current = ''
  for (const l of error.split('\n')) {
    const loc = l.match(/^\s*(?:-->|:::)\s+(.+?):\d+:\d+/)
    if (loc) { current = loc[1]; continue }
    // A new message (error, note, help): its quotes belong to the location that follows, and
    // a help's quotes show the code as the compiler suggests changing it.
    if (/^[a-z]+(\[E\d+\])?:/.test(l)) { current = ''; continue }
    const q = l.match(/^\s*(\d+)\s+\|(?: (.*))?$/)
    if (q && current === file) quoted.set(Number(q[1]), q[2] ?? '')
  }
  return quoted
}

/** Why a program cannot be a puzzle, or undefined when it can. */
function standsAlone(code: string): string | undefined {
  if (!/\bfn main\(/.test(code)) return 'no fn main'
  const lines = code.split('\n').filter(l => l.trim()).length
  if (lines > MAX_LINES) return `${lines} lines (more than ${MAX_LINES})`
  if (/^\s*(pub\s+)?mod\s+\w+\s*;/m.test(code) || /\buse\s+crate::/.test(code)) return 'needs another file (mod/use crate::)'
  if (/\bextern\s+crate\b/.test(code)) return 'extern crate'
  if (/#\[(test|cfg\(test\)|should_panic|tokio::|bench)/.test(code)) return 'test or async runtime attribute'
  // Names a path may start with: std's, and what this file declares or imports.
  const local = new Set(STD_ROOTS)
  for (const m of code.matchAll(/\b(?:mod|enum|struct|trait|type|union|fn|const|static|let(?:\s+mut)?|macro_rules!)\s+(\w+)/g)) local.add(m[1])
  for (const m of code.matchAll(/^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+([^;]+);/gm)) {
    const root = m[1].trim().split(/::|\s/)[0].replace(/^\{/, '')
    if (!local.has(root)) return `uses a crate (${root})`
    for (const name of m[1].matchAll(/\w+/g)) local.add(name[0])
  }
  // A path like `rand::random()` with no `use`: a crate, unless the file declared that name.
  const stripped = code.replace(/"(?:[^"\\]|\\.)*"/g, '""').replace(/\/\/.*$/gm, '')
  for (const m of stripped.matchAll(/(?<![\w:.])([a-z_]\w*)::(?!<)/g)) if (!local.has(m[1])) return `uses a crate (${m[1]}::)`
  for (const m of stripped.matchAll(/#\[([a-z_]\w*)::/g)) return `crate attribute (${m[1]}::)`
  return undefined
}

/**
 * The code to show: the program as it ran, with trailing comments that give the answer away
 * removed when that cannot change what the reader is shown (the compiler does not quote that
 * line). Undefined when a giveaway cannot be removed.
 */
function withoutGiveaways(code: string, outcome: Outcome, text: string, file: string): { code: string; stripped: string[] } | { why: string } {
  const { comments, ok } = lexComments(code)
  const bad = comments.filter(c => GIVEAWAY.test(c.text))
  if (!bad.length) return { code, stripped: [] }
  if (!ok) return { why: 'a comment gives the answer away (and the file could not be read safely)' }
  const quoted = outcome === 'fails' ? quotedLines(text, file) : new Map<number, string>()
  for (const c of bad) {
    if (!c.trailing) return { why: `a comment gives the answer away: ${c.text.trim().slice(0, 60)}` }
    if (c.block) return { why: `a block comment gives the answer away: ${c.text.trim().slice(0, 60)}` }
    if (quoted.has(c.line + 1)) return { why: `a comment the compiler quotes gives the answer away: ${c.text.trim().slice(0, 60)}` }
  }
  const lines = code.split('\n')
  for (const c of bad) lines[c.line] = lines[c.line].slice(0, c.col).trimEnd()
  return { code: lines.join('\n'), stripped: bad.map(c => c.text) }
}

/** The first sentence of some Markdown prose. */
const firstSentence = (s: string) => {
  const one = s.replace(/\s+/g, ' ').trim()
  const m = one.match(/^(.+?[.!?])(\s+(?=[A-Z`*[(])|$)/)
  return (m ? m[1] : one).trim()
}

/** Headings of an MDX page with their slugs, as Astro's heading ids make them. */
async function headingsOf(mdx: string, plain: (s: string) => string) {
  const { default: Slugger } = await import('github-slugger')
  const slugger = new Slugger()
  const out: { line: number; slug: string }[] = []
  let fence = false
  mdx.split('\n').forEach((l, i) => {
    if (/^\s*(```|~~~)/.test(l)) fence = !fence
    if (fence) return
    const m = l.match(/^(#{1,6})\s+(.+?)\s*#*\s*$/)
    if (m) out.push({ line: i, slug: slugger.slug(plain(m[2])) })
  })
  return out
}
const anchorAt = (heads: { line: number; slug: string }[], line: number) => [...heads].reverse().find(h => h.line < line)?.slug

/** The guide whose programs are written for the game: every one must compile and then panic. */
export const PLAY_PANICS = 'play-panics'

/** topics.yaml's `name: href` lines (whole-line comments and blank lines skipped). */
export function parseTopics(text: string): Record<string, string> {
  const out: Record<string, string> = {}
  for (const l of text.split('\n')) {
    const t = l.trim()
    if (!t || t.startsWith('#')) continue
    const m = t.match(/^(\w+):\s*(\S+)$/)
    if (!m) throw new Error(`puzzles: topics.yaml: cannot read the line "${l}"`)
    out[m[1]] = m[2]
  }
  return out
}

/** Output that is rustc's diagnostics (a build that failed), not a program's own run. */
const compileFailed = (out: string) => /^error\[E\d{4}\]: /m.test(out) || (/^error: /m.test(out) && /^\s*(?:-->|:::) \S+:\d+:\d+/m.test(out))

/** A panic names the OS thread id, which changes between runs: show it as the lessons do. */
const steadyThread = (out: string) => out.replace(/(thread '[^']*') \(\d+\)/g, '$1 (1)')

/** The puzzle pool, from the extract data. Throws if two programs hash to the same id. */
export async function buildPool(input: PoolInput): Promise<BuildResult> {
  const { notes, errorPage, inline, plain } = input
  const cands: Candidate[] = []
  const excluded: Excluded[] = []
  const errCode = (e: string) => e.match(/^error\[(E\d{4})\]/m)?.[1]
  const meansOf = (e: string) => { const c = errCode(e); return c && notes[c] ? inline(firstSentence(notes[c].means)) : undefined }
  const panicLine = (out: string) => {
    const lines = out.split('\n')
    const at = lines.findIndex(l => /panicked at /.test(l))
    const msg = at >= 0 ? lines[at + 1]?.trim() : undefined
    return msg ? `It stopped with: <code>${msg.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</code>` : undefined
  }
  // Output-based outcome for a program that compiled.
  const ran = (out: string, exit: number): Outcome | string => {
    const panicked = /panicked at /.test(out)
    if (exit === 0) return panicked ? 'exits 0 but prints a panic (a thread panicked): ambiguous' : 'compiles'
    if (panicked && exit === 101) return 'panics'
    return `exits with ${exit} without a panic`
  }

  for (const l of input.lessons) {
    const href = `/learn/${l.id}/`
    const mdx = input.lessonMdx[l.id]
    const heads = mdx ? await headingsOf(mdx, plain) : []
    const mdxLines = mdx?.split('\n') ?? []
    if (l.gotcha?.code && l.gotcha.error) {
      cands.push({ where: `${l.id}: gotcha`, code0: l.gotcha.code, outcome: 'fails', text: l.gotcha.error, cmd: '$ cargo build', file: 'src/main.rs',
        code: errCode(l.gotcha.error), why: inline(firstSentence(l.gotcha.rust_sees)), from: { title: l.title, href: `${href}#gotcha`, kind: 'gotcha' },
        gotcha: { langs: l.gotcha.langs, fixed: l.gotcha.fixed } })
    }
    for (const [f, s] of Object.entries<any>(l.snippets ?? {})) {
      if (s.lang !== 'rust') continue
      const where = `${l.id}: snippets/${f}`
      if (s.mode) { excluded.push({ where, why: `runs in ${s.mode} mode` }); continue }
      if (s.varies) { excluded.push({ where, why: 'output varies between runs' }); continue }
      if (/^check-/.test(f)) { excluded.push({ where, why: 'a check program, not shown on the page' }); continue }
      // Only programs the page shows, so "Learn why" leads to them.
      const at = mdxLines.findIndex(x => x.includes(`<Snippet file="${f}"`))
      if (at < 0) { excluded.push({ where, why: 'not shown on the lesson page' }); continue }
      const anchor = anchorAt(heads, at)
      const from = { title: l.title, href: anchor ? `${href}#${anchor}` : href, kind: 'snippet' as const }
      if (s.error !== undefined) {
        cands.push({ where, code0: s.code, outcome: 'fails', text: s.error, cmd: '$ cargo build', file: 'src/main.rs', code: errCode(s.error), why: meansOf(s.error), from })
      } else {
        const o = ran(s.out ?? '', Number(s.exit ?? 0))
        if (o !== 'compiles' && o !== 'panics') { excluded.push({ where, why: o }); continue }
        cands.push({ where, code0: s.code, outcome: o, text: s.out ?? '', cmd: '$ cargo run', file: 'src/main.rs',
          ...(o === 'panics' ? { why: panicLine(s.out ?? '') } : {}), from })
      }
    }
    for (const q of l.faq ?? []) {
      if (!q.bad?.code || !q.bad.error) continue
      cands.push({ where: `${l.id}: FAQ`, code0: q.bad.code, outcome: 'fails', text: q.bad.error, cmd: '$ cargo build', file: 'src/main.rs',
        code: errCode(q.bad.error), why: meansOf(q.bad.error), from: { title: l.title, href: `${href}#questions`, kind: 'faq' } })
    }
  }

  // Guides: a guide's id is its page's last segment (app-errors: build/app-errors), or its
  // track and name joined by a dash (further-performance: further/performance) — the same
  // rule as errorIndex.ts.
  const docOf = (id: string) =>
    input.docs.find(d => d.id.endsWith(`/${id}`) || d.id === id || d.id === id.replace('-', '/') || d.id === id.replace(/^project-/, 'projects/'))
    ?? input.docs.find(d => d.id === id.replace(/^checkpoint-/, 'checkpoints/') || (id === 'std-tour' && d.id === 'std/tour'))
  for (const g of input.guides) {
    if (g.id === PLAY_PANICS) continue
    const doc = docOf(g.id)
    if (!doc) continue
    const href = `/${doc.id}/`
    if (g.gotcha && (g.gotcha.kind ?? 'compile') === 'compile' && g.gotcha.code && g.gotcha.error) {
      cands.push({ where: `${g.id}: gotcha`, code0: g.gotcha.code, outcome: 'fails', text: g.gotcha.error, cmd: g.gotcha.error_cmd ?? '$ cargo build',
        file: g.gotcha.code_name ?? 'src/main.rs', code: errCode(g.gotcha.error), why: inline(firstSentence(g.gotcha.rust_sees)),
        from: { title: doc.title, href: `${href}#gotcha`, kind: 'gotcha' }, gotcha: { langs: g.gotcha.langs, fixed: g.gotcha.fixed } })
    }
    if (!g.id.startsWith('checkpoint-') || !doc.body) continue
    // A checkpoint question is a <Files> tag (one file) and the run that answers it: the
    // tag's own `run`, or the <Session> that follows it.
    const body = doc.body.split('\n')
    const heads = await headingsOf(doc.body, plain)
    let shown: { dir: string; file: string; line: number } | undefined
    body.forEach((l, i) => {
      const files = l.match(/<Files guide="[^"]+" dir="([^"]+)" files=\{\["([^"\]]+)"\]\}(?: run="([^"]+)")? \/>/)
      const session = l.match(/<Session guide="[^"]+" run="([^"]+)" \/>/)
      if (files) shown = { dir: files[1], file: files[2], line: i }
      const run = files?.[3] ?? session?.[1]
      if (!run || !shown) return
      const where = `${g.id}: ${run}`
      const steps = g.sessions?.[run]
      const code0 = g.files?.[shown.dir]?.[shown.file]
      const anchor = anchorAt(heads, shown.line)
      const from = { title: doc.title, href: anchor ? `${href}#${anchor}` : href, kind: 'checkpoint' as const }
      const file = shown.file.startsWith('src/') ? shown.file : `src/bin/${shown.file}`
      shown = undefined
      if (!steps || steps.length !== 1 || !code0) { excluded.push({ where, why: 'not one file and one run' }); return }
      const s = steps[0]
      if (!/^\$ cargo run --bin \w+$/.test(s.show)) { excluded.push({ where, why: `not a plain run (${s.show})` }); return }
      // The answer: the paragraph after the run, up to the first sentence.
      let k = i + 1
      while (k < body.length && !body[k].trim()) k++
      const para = body[k] && !/^([<#|]|See )/.test(body[k].trim()) ? body[k] : undefined
      const why = para ? inline(firstSentence(para)) : undefined
      // A failed step is a compile error only if rustc said so: `cargo run` also fails when
      // the program builds and then panics or returns an error.
      if (s.error && compileFailed(s.out)) {
        cands.push({ where, code0, outcome: 'fails', text: s.out, cmd: s.show, file, code: errCode(s.out), why: why ?? meansOf(s.out), from })
      } else {
        const o = ran(s.out, s.exit)
        if (o !== 'compiles' && o !== 'panics') { excluded.push({ where, why: o }); return }
        cands.push({ where, code0, outcome: o, text: steadyThread(s.out), cmd: s.show, file, why: o === 'panics' ? panicLine(s.out) ?? why : why, from })
      }
    })
  }

  // Programs written for the game: one `cargo run --bin pNN` each, which must compile and then
  // panic. A program that does anything else, or a link to a lesson heading that does not
  // exist, stops the build rather than going in mislabelled.
  const play = input.guides.find(g => g.id === PLAY_PANICS)
  if (play) {
    const topics = parseTopics(input.playTopics ?? '')
    const lessonById = new Map(input.lessons.map(l => [l.id, l]))
    const slugs = new Map<string, Set<string>>()
    for (const [name, steps] of Object.entries<any[]>(play.sessions ?? {})) {
      const where = `${PLAY_PANICS}: ${name}`
      const file = `src/bin/${name}.rs`
      const code0 = play.files?.rust?.[file]
      if (!code0 || steps?.length !== 1) throw new Error(`puzzles: ${where} is not one file (${file}) and one run`)
      const s = steps[0]
      const o = ran(s.out ?? '', Number(s.exit))
      if (o !== 'panics') throw new Error(`puzzles: ${where} is supposed to compile and then panic, but it ${o === 'compiles' ? 'ran to the end' : o}`)
      const href = topics[name]
      const m = href?.match(/^\/learn\/([\w-]+)\/(?:#([\w-]+))?$/)
      const lesson = m && lessonById.get(m[1])
      if (!m || !lesson) throw new Error(`puzzles: topics.yaml has no lesson link for ${name} (${href ?? 'missing'})`)
      if (m[2]) {
        if (!slugs.has(m[1])) slugs.set(m[1], new Set((await headingsOf(input.lessonMdx[m[1]] ?? '', plain)).map(h => h.slug)))
        if (!slugs.get(m[1])!.has(m[2])) throw new Error(`puzzles: topics.yaml links ${name} to ${href}, but that lesson has no heading #${m[2]}`)
      }
      cands.push({ where, code0, outcome: 'panics', text: steadyThread(s.out), cmd: s.show, file, why: panicLine(s.out),
        from: { title: lesson.title, href, kind: 'game' } })
    }
    for (const name of Object.keys(topics)) if (!play.sessions?.[name]) throw new Error(`puzzles: topics.yaml names ${name}, which ${PLAY_PANICS} does not run`)
  }

  // Filter, strip, check, deduplicate.
  const kept: (Candidate & { shown: string })[] = []
  const seen = new Map<string, string>()
  const stripped: Excluded[] = []
  for (const c of cands) {
    const alone = standsAlone(c.code0)
    if (alone) { excluded.push({ where: c.where, why: alone }); continue }
    if (c.outcome === 'fails') {
      // A "won't compile" answer must show the compiler's words, not a program's run.
      if (!compileFailed(c.text)) throw new Error(`puzzles: ${c.where} is labelled "won't compile", but its output is not a compiler error:\n${c.text.slice(0, 300)}`)
      // The error must quote the code as shown: a guard against pairing a program with
      // another program's output.
      const quoted = quotedLines(c.text, c.file)
      const src = c.code0.split('\n')
      // (A line inside a multi-line span has the span's bar before it: compare the ends.)
      const norm = (s: string) => s.replace(/\s+/g, ' ').trim()
      const off = [...quoted].find(([n, t]) => {
        const want = norm(src[n - 1] ?? '\u0000'), got = norm(t)
        return want ? !got.endsWith(want) : got.replace(/[|/\\_ ]/g, '') !== ''
      })
      if (off) { excluded.push({ where: c.where, why: `the error quotes line ${off[0]} differently from the code` }); continue }
    }
    const shown = withoutGiveaways(c.code0, c.outcome, c.text, c.file)
    if ('why' in shown) { excluded.push({ where: c.where, why: shown.why }); continue }
    for (const t of shown.stripped) stripped.push({ where: c.where, why: t })
    const key = shown.code.trim()
    if (seen.has(key)) { excluded.push({ where: c.where, why: `same program as ${seen.get(key)}` }); continue }
    seen.set(key, c.where)
    kept.push({ ...c, shown: shown.code })
  }

  // Highlight with the site's code themes, and the same contrast fix Expressive Code applies
  // (its default minimum of 5.5:1 against each theme's background), so a puzzle's colours are
  // the colours of the code panels on the lessons.
  const { codeToTokensWithThemes } = await import('shiki')
  const { ensureColorContrastOnBackground } = await import('@expressive-code/core')
  const palette: [string, string, 1?][] = []
  const pIndex = new Map<string, number>()
  const colourOf = (dark: string, light: string, italic: boolean) => {
    const d = ensureColorContrastOnBackground(dark, '#24292e', 5.5).toUpperCase()
    const l = ensureColorContrastOnBackground(light, '#ffffff', 5.5).toUpperCase()
    const key = `${d}|${l}|${italic ? 1 : 0}`
    if (!pIndex.has(key)) { pIndex.set(key, palette.length); palette.push(italic ? [d, l, 1] : [d, l]) }
    return pIndex.get(key)!
  }
  const puzzles: Puzzle[] = []
  const ids = new Map<string, string>()
  for (const c of kept) {
    const code = c.shown.replace(/\n+$/, '')
    const lines = await codeToTokensWithThemes(code, { lang: 'rust', themes: { dark: 'github-dark', light: 'github-light' } })
    let hl = ''
    lines.forEach((toks, li) => {
      if (li) hl += '\n'
      let last = -1
      for (const t of toks) {
        const v = t.variants
        const i = colourOf(v.dark.color ?? '#E1E4E8', v.light.color ?? '#24292E', ((v.dark.fontStyle ?? 0) & 1) === 1)
        if (i !== last) { hl += String.fromCharCode(MARK + i); last = i }
        hl += t.content
      }
    })
    if (plainCode(hl) !== code) throw new Error(`puzzles: highlighting changed the code of ${c.where}`)
    const id = hash(code).toString(36)
    if (ids.has(id)) throw new Error(`puzzles: ${c.where} and ${ids.get(id)} have the same id ${id}`)
    ids.set(id, c.where)
    const text = c.text.replace(/\n+$/, '')
    const langs = Object.fromEntries(Object.entries(c.gotcha?.langs ?? {}).filter(([, v]) => v?.says).map(([k, v]) => [k, inline(v.says!)]))
    const f = c.gotcha?.fixed
    const fix = f?.code && (!f.lang || f.lang === 'rust') && (!f.name || f.name.endsWith('.rs'))
      ? { code: f.code.replace(/\n+$/, ''), ...(f.out ? { out: f.out.replace(/\n+$/, '') } : {}), ...(f.cmd ? { cmd: f.cmd } : {}), ...(f.name ? { file: f.name } : {}) }
      : undefined
    const usually = !fix && c.code && notes[c.code]?.usually ? inline(notes[c.code].usually) : undefined
    const why = c.why ?? (input.explanations?.[id] ? inline(input.explanations[id]) : undefined)
    puzzles.push({
      id, hl, outcome: c.outcome, text, cmd: c.cmd, file: c.file,
      ...(c.code ? { code: c.code } : {}), ...(why ? { why } : {}), from: c.from,
      ...(errorPage(c.code) ? { errorPage: errorPage(c.code) } : {}),
      d: difficulty({ outcome: c.outcome, code, text, errorCode: c.code, langs: c.gotcha?.langs }),
      ...(Object.keys(langs).length ? { langs } : {}), ...(fix ? { fix } : {}), ...(usually ? { usually } : {}),
    })
  }
  // An explanation for a program that is no longer in the pool (edited, or left out) is stale.
  const stale = Object.keys(input.explanations ?? {}).filter(k => !ids.has(k))
  if (stale.length) throw new Error(`puzzles: play-explanations.ts has explanations for ids that are not in the pool: ${stale.join(', ')}`)
  const dropped = excluded.filter(e => e.where.startsWith(`${PLAY_PANICS}:`))
  if (dropped.length) throw new Error(`puzzles: programs written for the game were left out: ${dropped.map(e => `${e.where} (${e.why})`).join('; ')}`)
  if (palette.length > 0xff) throw new Error('puzzles: more than 256 colours')
  return { palette, puzzles, excluded, stripped }
}
