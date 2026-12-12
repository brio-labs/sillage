export const scopes = ['All', 'Applications', 'Files', 'Commands']
const commands = [
  { key: 'sources', name: 'Add Files or Folders', icon: 'add', color: 'blue', primary: 'Manage Sources', keywords: 'sources index settings' },
  { key: 'calculator', name: 'Calculator', icon: 'calc', color: 'orange', primary: 'Calculate', keywords: 'math arithmetic' },
  { key: 'refresh', name: 'Refresh Sources', icon: 'refresh', color: 'mint', primary: 'Refresh', keywords: 'rescan index' },
  { key: 'quit', name: 'Quit Sillage', icon: 'quit', color: 'rose', primary: 'Quit', keywords: 'exit' }
]
const preferred = [
  /^(firefox|mozilla firefox|google chrome|safari|microsoft edge|chromium)$/i,
  /^(visual studio code|code|zed|sublime text|textedit|notepad|kate)$/i,
  /^(files|dolphin|finder|file explorer|thunar|nautilus)$/i,
  /^(terminal|windows terminal|console|konsole|kitty|ghostty|iterm|alacritty)$/i
]

function suggestions(apps, recent) {
  const ids = new Set(recent)
  for (const match of preferred) {
    const app = apps.find(a => match.test(a.name))
    if (app) ids.add(app.id)
  }
  for (const app of apps) ids.add(app.id)
  const byId = new Map(apps.map(app => [app.id, app]))
  return [...ids].map(id => byId.get(id)).filter(Boolean).slice(0, 4)
}

function fileKind(name) {
  if (/\.pdf$/i.test(name)) return ['file', 'rose']
  if (/\.(png|jpe?g)$/i.test(name)) return ['image', 'mint']
  if (/\.(csv|tsv)$/i.test(name)) return ['table', 'mint']
  if (/\.(rs|py|js|ts|jsx|tsx|json|go|java|cpp|toml|yaml|yml|h|c)$/i.test(name)) return ['code', 'orange']
  return ['file', /\.mdx?$/i.test(name) ? 'violet' : 'blue']
}

export function groups({text, scope, result, hits, pins, recent}) {
  const term = text.toLowerCase().trim()
  const apps = result.apps.map(([id, name]) => ({
    id, key: 'app-' + id, name, type: 'app', primary: 'Open Application', pinned: pins.has(id)
  }))
  const docs = hits.map(({name, line, lines, excerpt, path}, id) => {
    const [icon, color] = fileKind(name)
    return { type: 'document', key: 'doc-' + id, id, serial: result.serial, name, icon, color, path, line, lines, page: 0, pages: 1,
      detail: excerpt || path, meta: line ? 'Line ' + line : 'File', primary: line ? 'Copy Passage' : 'Copy Path' }
  })
  const actions = commands.filter(command => term.split(/\s+/).every(word =>
    (command.name + ' ' + command.keywords).toLowerCase().includes(word)
  )).map(item => ({...item, type: 'command'}))
  const output = []
  function add(label, rows) { if (rows.length) output.push({label, rows}) }

  if (result.answer && ['All', 'Commands', 'Calculator'].includes(scope)) {
    add('Calculator', [{type: 'answer', key: 'answer', name: result.answer, detail: text, primary: 'Copy Result'}])
  }
  if (scope === 'Calculator') return output
  if (scope === 'All' && !term) {
    const pinned = apps.filter(a => a.pinned)
    add('Pinned', pinned)
    add('Suggestions', suggestions(apps.filter(a => !a.pinned), recent).slice(0, Math.max(0, 4 - pinned.length)))
    add('Commands', actions.slice(0, 2))
    return output
  }
  const exact = apps.filter(a => a.name.toLowerCase() === term)
  if (scope === 'All') add('Best Match', exact)
  if (scope === 'All' || scope === 'Files') add('Files', docs)
  if (scope === 'All' || scope === 'Applications') add('Applications', scope === 'All' ? apps.filter(a => !exact.includes(a)) : apps)
  if (scope === 'All' || scope === 'Commands') add('Commands', actions)
  return output
}
