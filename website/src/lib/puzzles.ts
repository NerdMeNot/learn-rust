// "Will it compile?" (/play/): the puzzle pool, and how a day's five are chosen.
//
// The pool is built at build time from the extract data only, so every program and every
// result is from a real run: lesson gotchas, the Rust snippets a lesson page shows, FAQ
// programs that do not compile, std-only guide gotchas, and the checkpoint questions. A
// program gets in when it stands alone (one file, `fn main`, std only, default build, at most
// MAX_LINES lines), its outcome is one of the three the game asks about, its output does not
// vary between runs, and no comment in it says what happens.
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
  from: { title: string; href: string; kind: 'gotcha' | 'snippet' | 'faq' | 'checkpoint' }
  /** The error code's own page, when it has one. */
  errorPage?: string
}
/** Each colour as [dark, light, italic?]: the same colours Expressive Code gives the site's code panels. */
export type Pool = { palette: [string, string, 1?][]; puzzles: Puzzle[] }

export const MAX_LINES = 16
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

/**
 * The ids of day `n`'s puzzles, in the order they are asked. Each outcome has a fixed deck
 * (its puzzles ordered by a hash of their ids), and the days deal from the decks in turn, so
 * nobody sees a program twice until a deck has gone round; each round reorders the deck.
 * Adding a program to the site changes the order only around it.
 */
export function dailyPicks(ids: Record<Outcome, string[]>, n: number): string[] {
  const have = { compiles: ids.compiles.length, fails: ids.fails.length, panics: ids.panics.length }
  const used: Record<Outcome, number> = { compiles: 0, fails: 0, panics: 0 }
  for (let d = 1; d < n; d++) {
    const c = dayCounts(d, have)
    for (const o of OUTCOMES) used[o] += c[o]
  }
  const decks = new Map<string, string[]>()
  const deck = (o: Outcome, round: number) => {
    const key = `${o}:${round}`
    if (!decks.has(key)) decks.set(key, [...ids[o]].sort((a, b) => hash(`${key}:${a}`) - hash(`${key}:${b}`) || (a < b ? -1 : 1)))
    return decks.get(key)!
  }
  const picks: string[] = []
  const c = dayCounts(n, have)
  for (const o of OUTCOMES) {
    for (let k = 0; k < c[o]; k++) {
      const at = used[o] + k
      const round = Math.floor(at / have[o])
      picks.push(deck(o, round)[at % have[o]])
    }
  }
  return shuffle(picks, rng(hash(`lr-play:order:${n}`)))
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
}
export type Excluded = { where: string; why: string }
export type BuildResult = Pool & { excluded: Excluded[]; stripped: Excluded[] }

type Candidate = Omit<Puzzle, 'id' | 'hl' | 'errorPage'> & { code0: string; where: string }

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
        code: errCode(l.gotcha.error), why: inline(firstSentence(l.gotcha.rust_sees)), from: { title: l.title, href: `${href}#gotcha`, kind: 'gotcha' } })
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
    const doc = docOf(g.id)
    if (!doc) continue
    const href = `/${doc.id}/`
    if (g.gotcha && (g.gotcha.kind ?? 'compile') === 'compile' && g.gotcha.code && g.gotcha.error) {
      cands.push({ where: `${g.id}: gotcha`, code0: g.gotcha.code, outcome: 'fails', text: g.gotcha.error, cmd: g.gotcha.error_cmd ?? '$ cargo build',
        file: g.gotcha.code_name ?? 'src/main.rs', code: errCode(g.gotcha.error), why: inline(firstSentence(g.gotcha.rust_sees)),
        from: { title: doc.title, href: `${href}#gotcha`, kind: 'gotcha' } })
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
      if (s.error) {
        cands.push({ where, code0, outcome: 'fails', text: s.out, cmd: s.show, file, code: errCode(s.out), why: why ?? meansOf(s.out), from })
      } else {
        const o = ran(s.out, s.exit)
        if (o !== 'compiles' && o !== 'panics') { excluded.push({ where, why: o }); return }
        cands.push({ where, code0, outcome: o, text: s.out, cmd: s.show, file, why: why ?? (o === 'panics' ? panicLine(s.out) : undefined), from })
      }
    })
  }

  // Filter, strip, check, deduplicate.
  const kept: (Candidate & { shown: string })[] = []
  const seen = new Map<string, string>()
  const stripped: Excluded[] = []
  for (const c of cands) {
    const alone = standsAlone(c.code0)
    if (alone) { excluded.push({ where: c.where, why: alone }); continue }
    if (c.outcome === 'fails') {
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
    puzzles.push({
      id, hl, outcome: c.outcome, text: c.text.replace(/\n+$/, ''), cmd: c.cmd, file: c.file,
      ...(c.code ? { code: c.code } : {}), ...(c.why ? { why: c.why } : {}), from: c.from,
      ...(errorPage(c.code) ? { errorPage: errorPage(c.code) } : {}),
    })
  }
  if (palette.length > 0xff) throw new Error('puzzles: more than 256 colours')
  return { palette, puzzles, excluded, stripped }
}
