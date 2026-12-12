import {showPreview, step, toggle, collapsePreview} from './preview.js'
import {selection, reveal} from './motion.js'
import {groups, scopes} from './palette.js'
import {$, el, svg, keys, row, clearRows, button} from './elements.js'

const {invoke} = window.__TAURI__.core
const {listen} = window.__TAURI__.event
const input = $('query'), results = $('results'), menu = $('menu')
const mod = /Mac/.test(navigator.platform) ? '⌘' : 'Ctrl'
const themes = ['Aurora', 'Obsidian', 'Graphite']
try {
  const preferred = localStorage.getItem('appearance')
  if (themes.includes(preferred)) document.body.dataset.theme = preferred
} catch { /* Session-only when web storage is unavailable. */ }
const state = {scope: 'All', text: '', result: {apps: []}, hits: [], pins: new Set(), recent: []}
let items = [], selected = 0, moved = false, settings = false, busy = false
let version = 0, pending, lastReply, waiting = false, status = 'Sources', toast
const windowAction = action => invoke('window_action', {action})
const current = () => items[selected]
const compact = () => document.body.classList.contains('compact')
function setCompact(value) {
  document.body.classList.toggle('compact', value)
  input.setAttribute('aria-expanded', String(!value && !settings))
}

// A dismissed palette must not flash the previous query, paths or preview
// on the next activation. Keep pins, recents and the approved index in memory.
function rest() {
  version++
  waiting = moved = settings = false
  state.scope = 'All'
  state.text = input.value = ''
  state.result = {apps: []}
  state.hits = []
  items = []
  lastReply = pending = null
  clearTimeout(toast)
  toast = null
  updateStatus('Sources')
  $('roots').replaceChildren()
  $('settings').hidden = true
  $('bar').hidden = $('workspace').hidden = false
  $('scope').firstElementChild.textContent = 'All'
  input.placeholder = 'Search apps, files, and commands…'
  closeMenu()
  menu.replaceChildren()
  options = []
  clearRows()
  collapsePreview()
  setCompact(true)
  select(0, false)
}
function browse() {
  focusSearch()
  return search(false, true)
}
function notify(message) {
  clearTimeout(toast)
  $('status').textContent = message
  reveal($('brand'), 'translateY(4px)')
  toast = setTimeout(() => { $('status').textContent = status; toast = null }, 2000)
}
function updateStatus(message) {
  status = message
  if (!toast) $('status').textContent = status
}
function focusSearch() { if (!settings) input.focus({preventScroll:true}) }
function select(index, scroll = true) {
  $('row-' + selected)?.setAttribute('aria-selected', 'false')
  selected = index
  const node = $('row-' + selected)
  node?.setAttribute('aria-selected', 'true')
  if (node) input.setAttribute('aria-activedescendant', node.id)
  else input.removeAttribute('aria-activedescendant')
  if (scroll) node?.scrollIntoView({block: 'nearest'})
  selection(node)
  const height = compact() ? 90 : settings || !state.text ? 456 :
    items.length === 0 || current()?.type === 'answer' ? 298 :
    Math.min(408, 144 + results.lastElementChild.offsetTop + results.lastElementChild.offsetHeight)
  showPreview(settings ? null : current(), state.text, height)
  const label = settings ? 'Back to Search' : current()?.primary
  $('primary').hidden = !label
  $('primary').replaceChildren(label || '', ...keys(settings ? 'Esc' : 'Enter'))
}
function render() {
  const keep = moved ? current()?.key : null
  const top = results.scrollTop
  clearRows()
  items = []
  for (const group of groups(state)) {
    results.append(el('h2', '', group.label))
    for (const item of group.rows) {
      const index = items.push(item) - 1
      const node = row(item, index, state.text)
      node.onclick = () => {select(index, false); run(item)}
      node.oncontextmenu = e => {e.preventDefault(); select(index, false); actions()}
      results.append(node)
    }
  }
  if (!items.length) {
    const empty = el('div', 'empty')
    const calc = state.scope === 'Calculator'
    const files = state.scope === 'Files' && !state.result.has_sources
    const loading = waiting && ['Files', 'All'].includes(state.scope)
    if (loading) empty.classList.add('loading')
    empty.append(svg(calc ? 'calc' : files ? 'folder' : 'search'), el('strong','',
      calc ? 'Enter a calculation' : files ? 'No sources yet' : loading ? 'Searching files…' :
      state.scope === 'Files' && !state.text ? 'Type to search your files' : 'No results'))
    if (calc) empty.append(el('span', '', 'Try 24 * (8 + 2)'))
    else if (!loading) {
      const reset = el('button', '', files ? 'Add Files or Folders' : state.scope === 'All' ? 'Clear Search' : 'Search Everything')
      reset.onclick = () => files ? showSettings() : setScope('All', state.scope === 'All')
      empty.append(reset)
    }
    results.append(empty)
  }
  results.scrollTop = keep ? top : 0
  select(Math.max(0, items.findIndex(item => item.key === keep)), !!keep)
}
function acceptReply(reply) {
  if (reply.serial !== state.result.serial || !waiting) return
  waiting = false
  state.hits = reply.items
  const r = reply.report
  const count = r ? [r.files + (r.files === 1 ? ' file' : ' files'),
    r.skipped && r.skipped + ' skipped', r.limited && 'Limit reached'].filter(Boolean).join(' · ') : 'Index unavailable'
  updateStatus(count)
  render()
}
function search(refresh = false, browseAll = false) {
  if (!refresh && !browseAll && !settings && !input.value && state.scope === 'All') {
    rest()
    return Promise.resolve()
  }
  setCompact(false)
  collapsePreview()
  const id = ++version
  const text = input.value
  closeMenu()
  moved = false
  waiting = false
  pending = invoke('query', {text, refresh, files: ['All','Files'].includes(state.scope)}).then(result => {
    if (id !== version) return
    Object.assign(state, {text, result, hits: []})
    waiting = result.searching
    if (!waiting) updateStatus('Sources')
    else if (refresh) updateStatus('Indexing…')
    if (waiting && lastReply?.serial === result.serial) acceptReply(lastReply)
    else render()
  }).catch(err => notify(String(err)))
  return pending
}
function setScope(scope, clear = false) {
  state.scope = scope
  $('scope').firstElementChild.textContent = scope
  input.placeholder = ({All: 'Search apps, files, and commands…', Calculator: 'Enter a calculation…'})[scope] || 'Search ' + scope.toLowerCase() + '…'
  if (clear) input.value = ''
  focusSearch()
  return search()
}
async function run(item, action = 'copy', keepOpen = false) {
  if (busy || !item) return
  closeMenu()
  busy = true
  try {
    if (item.type === 'app') {
      await invoke('launch', {id: item.id})
      state.recent = [item.id, ...state.recent.filter(id => id !== item.id)].slice(0,4)
      await remember()
    } else if (item.type === 'document') {
      await invoke('document', {serial:item.serial, id:item.id, line:item.line, action})
      if (action !== 'open') {
        if (keepOpen) notify(item.line ? 'Passage copied' : 'Path copied')
        else await windowAction('hide')
      }
    } else if (item.type === 'answer') {
      await invoke('copy_calculation', {text:item.detail})
      if (keepOpen) notify('Result copied')
      else await windowAction('hide')
    } else if (item.key === 'sources') await showSettings()
    else if (item.key === 'calculator') await setScope('Calculator', true)
    else if (item.key === 'refresh') await search(true)
    else if (item.key === 'quit') await windowAction('quit')
  } catch (error) {
    notify(String(error))
    if (item.type === 'document') search(true)
  } finally { busy = false }
}

async function sources() {
  const roots = await invoke('list_sources')
  $('roots').replaceChildren()
  if (!roots.length) {
    const hint = el('div', 'empty')
    hint.append(svg('folder'), el('strong','','No sources added'), el('span','','Choose files or folders above to start searching.'))
    $('roots').append(hint)
  }
  for (const [id, [path, paused]] of roots.entries()) {
    const line = el('div','source')
    const label = el('span','name',path)
    label.title = path
    line.append(svg('folder'), label, el('span','meta',paused ? 'Paused' : 'Active'),
      button(paused ? 'Resume' : 'Pause', paused ? 'play' : 'pause', () => change(id,false)),
      button('Remove source','close',() => change(id,true)))
    $('roots').append(line)
  }
}
async function edit(command, args) {
  if (busy) return
  busy = true
  try {
    if (await invoke(command, args) !== false) await Promise.all([sources(), search(true)])
  } catch (error) { notify(String(error)) }
  finally { busy = false }
}
const change = (id,remove) => edit('change_source', {id,remove})
function showSettings(show = true) {
  closeMenu()
  settings = show
  if (!show && !input.value && state.scope === 'All') {
    rest()
    focusSearch()
    return
  }
  setCompact(false)
  collapsePreview()
  $('bar').hidden = $('workspace').hidden = show
  $('settings').hidden = !show
  select(selected,false)
  reveal(show ? $('settings') : $('workspace'), 'translateY(5px)')
  if (show) { $('files').focus(); return sources() }
  focusSearch()
}

let options = [], cursor = 0
function closeMenu() {
  menu.hidden = true
  $('actions').setAttribute('aria-expanded', 'false')
  $('scope').setAttribute('aria-expanded', 'false')
}
function highlight(index) {
  options[cursor]?.classList.remove('active')
  cursor = (index + options.length) % options.length
  options[cursor].classList.add('active')
  options[cursor].scrollIntoView({block:'nearest'})
}
function popup(entries, title, kind = 'actions') {
  const filter = kind === 'filter'
  if (!menu.hidden && menu.dataset.kind === kind) return closeMenu()
  closeMenu()
  menu.dataset.kind = kind
  menu.replaceChildren()
  menu.classList.toggle('filter', filter)
  $(filter ? 'scope' : 'actions').setAttribute('aria-expanded', 'true')
  if (title) menu.append(el('h2','',title))
  options = []
  for (const entry of entries) {
    if (!entry) { menu.append(el('hr')); continue }
    const [icon, name, shortcut, handler] = entry
    const option = button(name, icon, () => {closeMenu(); focusSearch(); handler()})
    option.setAttribute('role', 'menuitem')
    option.append(el('span','',name), ...keys(...shortcut))
    options.push(option)

    menu.append(option)
  }
  menu.hidden = false
  highlight(0)
  reveal(menu, 'translateY(4px) scale(.98)')
}
function remember() {
  return invoke('preferences', {value: {pins: [...state.pins], recent: state.recent}})
}
function pin(item) {
  if (state.pins.has(item.id)) state.pins.delete(item.id)
  else state.pins.add(item.id)
  remember()
  render()
}
function actions() {
  const item = !settings && current()
  const entries = []
  if (item) entries.push(['bolt',item.primary,['Enter'],() => run(item)])
  if (item?.type === 'app') entries.push(['pin',state.pins.has(item.id) ? 'Unpin Application' : 'Pin Application',[mod,'P'],() => pin(item)])
  if (item?.type === 'document') {
    entries.push(['split',$('preview').hidden ? 'Show Preview' : 'Hide Preview',[mod,'J'],() => toggle(item, state.text)])
    entries.push(['open','Open File',[mod,'O'],() => run(item,'open')])
    if (item.line) entries.push(['copy','Copy Citation',[mod,'Shift','C'],() => run(item,'cite')],['file','Copy Path',[],() => run(item,'path')])
  }

  if (item) entries.push(null)
  entries.push(['sun','Appearance',[mod,'T'],appearance])
  entries.push(settings ? ['back','Back to Search',['Esc'],() => showSettings(false)] :
    ['folder','Manage Sources',[mod,','],() => showSettings()],
    ['refresh','Refresh Sources',[mod,'R'],() => search(true)],null,
    ['quit','Quit Sillage',[mod,'Q'],() => windowAction('quit')])
  popup(entries, item?.name || 'Sillage')
}
function appearance() {
  const active = document.body.dataset.theme
  popup(themes.map(name => [name === active ? 'check' : 'sun', name, [], () => {
    document.body.dataset.theme = name
    try { localStorage.setItem('appearance', name) } catch { /* Session only. */ }
    selection($('row-' + selected))
    notify(name)
  }]), 'Appearance', 'themes')
}
function filters() {
  popup(scopes.map((s,i) => [s === state.scope ? 'check' : ['search','grid','file','bolt'][i], s, [], () => setScope(s)]), '', 'filter')
}
function escape() {
  if (!menu.hidden) closeMenu()
  else if (settings) showSettings(false)
  else windowAction('hide')
}
function keydown(e) {
  if (e.isComposing) return
  const key = e.key.toLowerCase(), cmd = e.ctrlKey || e.metaKey
  const delta = key === 'arrowup' ? -1 : key === 'arrowdown' ? 1 : 0
  if (key === 'control' || key === 'meta') {document.body.classList.add('shortcuts'); return}
  if (key === 'escape' && e.repeat) return
  if (key === 'escape') escape()
  else if (compact() && cmd && (key === 't' || key === 'k')) {
    browse().then(() => { if (!compact() && !input.value) (key === 't' ? appearance : actions)() })
  }
  else if (cmd && key === 't') appearance()
  else if (cmd && key === 'k') actions()
  else if (cmd && key === 'q') windowAction('quit')
  else if (cmd && key === ',') showSettings()
  else if (cmd && key === 'r') search(true)
  else if (!menu.hidden) {
    if (delta || key === 'tab') highlight(cursor + (delta || (e.shiftKey ? -1 : 1)))
    else if (key === 'enter') options[cursor].click()
    else { closeMenu(); focusSearch(); return }
  } else if (settings) return
  else if (cmd && key === 'j' && current()?.type === 'document') toggle(current(), state.text)
  else if (e.altKey && delta && !$('preview').hidden) step(current(), state.text, delta)
  else if (key === 'tab') setScope(scopes[(scopes.indexOf(state.scope) + (e.shiftKey ? 3 : 1)) % scopes.length])
  else if (compact() && (delta || key === 'enter')) browse()
  else if (delta && items.length) {moved = true; select((selected + delta + items.length) % items.length)}
  else if (key === 'enter' && !e.repeat) pending?.then(() => run(current(), 'copy', e.shiftKey))
  else if (cmd && /^[1-9]$/.test(key)) run(items[Number(key)-1])
  else if (cmd && key === 'p' && current()?.type === 'app') pin(current())
  else if (cmd && key === 'o' && current()?.type === 'document') run(current(), 'open')
  else if (cmd && e.shiftKey && key === 'c' && current()?.line) run(current(), 'cite')
  else return
  e.preventDefault()
}
document.addEventListener('keydown', keydown)
document.addEventListener('keyup', e => { if (!e.metaKey && !e.ctrlKey) document.body.classList.remove('shortcuts') })
window.onblur = () => document.body.classList.remove('shortcuts')
$('browse').onclick = browse
$('mark').onclick = () => showSettings()
$('toggle').title = 'Toggle preview · ' + mod + '+J'
$('toggle').onclick = () => toggle(current(), state.text)
$('previous').title = 'Previous · Alt+↑'
$('next').title = 'Next · Alt+↓'
$('previous').onclick = () => step(current(), state.text, -1)
$('next').onclick = () => step(current(), state.text, 1)
document.addEventListener('pointerdown', e => {
  if (!e.target.closest('#menu,#actions,#scope')) closeMenu()
  if (!settings && e.target !== input) e.preventDefault()
})
document.addEventListener('contextmenu', e => e.preventDefault())
$('bar').onmousedown = e => { if (e.button === 0 && !e.target.closest('button,input')) windowAction('drag') }
input.oninput = () => search()
$('actions').append(...keys(mod, 'K'))
$('actions').onclick = actions
$('scope').onclick = filters
$('brand').onclick = () => showSettings(!settings)
$('back').onclick = () => showSettings(false)
$('files').onclick = () => edit('choose', {folders:false})
$('folders').onclick = () => edit('choose', {folders:true})
$('refresh').onclick = () => search(true)
$('primary').onclick = () => settings ? showSettings(false) : run(current())
window.onfocus = focusSearch
async function start() {
  await listen('documents', ({payload}) => {
    if (!compact()) { lastReply = payload; acceptReply(payload) }
  })
  const prefs = await invoke('preferences', {value: null})
  state.pins = new Set(prefs.pins)
  state.recent = prefs.recent
  await listen('dismissed', rest)
  await listen('summon', () => { focusSearch(); reveal() })
  await document.fonts.load('500 14px Inter')
  await document.fonts.ready
  await windowAction('show')
  reveal()
  focusSearch()
}
start().catch(error => { notify(String(error)); windowAction('show') })
