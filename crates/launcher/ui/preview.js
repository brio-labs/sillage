import {$, el, highlight} from './elements.js'
import {reveal} from './motion.js'

const {invoke} = window.__TAURI__.core
const pane = $('preview'), reading = $('reading')
let ticket = 0, timer, enabled = false
let shape = 'false:90', resizing = Promise.resolve()

// Keep the narrow window stable while typing. Skip superseded requests.
function resize(wide, height) {
  const next = wide + ':' + height
  if (next === shape) return
  shape = next
  resizing = resizing.then(() => {
    if (shape === next) return invoke('layout', {wide, height})
  }).catch(() => { shape = '' })
}

export function collapsePreview() {
  enabled = false
  $('toggle').setAttribute('aria-pressed', 'false')
  pane.hidden = true
  invalidate()
}

function invalidate() {
  clearTimeout(timer)
  ++ticket
  reading.replaceChildren()
  $('location').removeAttribute('title')
  $('filename').textContent = $('position').textContent = $('location').lastElementChild.textContent = ''
}

function controls(item) {
  const count = item.lines.length || item.pages
  const i = item.line ? item.lines.indexOf(item.line) : item.page
  $('position').textContent = count > 1 ? (i + 1) + ' / ' + count : item.line ? 'Line ' + item.line : ''
  $('previous').hidden = $('next').hidden = count < 2
}

function renderLines(item, data, query) {
  const md = /\.mdx?$/i.test(item.name)
  reading.classList.toggle('codeblock', item.icon === 'code')
  for (const [i, text] of data.lines.entries()) {
    const n = data.start + i
    const line = el('div', 'line')
    const heading = md && /^#{1,6}\s+/.test(text)
    if (n === item.line) line.classList.add('match')
    const content = el('span', heading ? 'heading' : '')
    const display = heading ? text.replace(/^#+\s+/, '') : text
    if (md) {
      for (const part of display.split(/(\*\*[^*]+\*\*|`[^`]+`)/g)) {
        const bold = part.startsWith('**') && part.endsWith('**') && part.length > 4
        const code = part.startsWith('`') && part.endsWith('`') && part.length > 2
        content.append(highlight(el(bold ? 'strong' : code ? 'code' : 'span'),
          bold ? part.slice(2,-2) : code ? part.slice(1,-1) : part, query))
      }
    } else highlight(content, display, query)
    line.append(el('span', 'number', n), content)
    reading.append(line)
    if (n === item.line) {
      item.detail = text
      const row = document.querySelector('.row[aria-selected=true]')
      highlight(row.querySelector('small'), text, query, true)
      row.querySelector('.meta').textContent = 'Line ' + item.line
    }
  }
  if (!data.lines.length) reading.append(el('div', 'empty', 'Empty file'))
  reading.querySelector('.match')?.scrollIntoView({block:'center'})
}

async function load(item, query, id) {
  const {serial, line, page} = item
  try {
    const data = await invoke('preview', {serial, id:item.id, line, page})
    if (id !== ticket) return
    reading.replaceChildren()
    if (data.src) {
      const image = new Image()
      image.alt = item.name
      image.title = 'Click to zoom'
      image.onclick = () => image.classList.toggle('zoom')
      image.src = data.src
      reading.append(image)
      item.pages = data.pages
      controls(item)
    } else renderLines(item, data, query)
    reveal(reading, 'translateX(5px)')
  } catch (error) {
    if (id === ticket) reading.replaceChildren(el('div', 'empty', String(error)))
  }
}

export function showPreview(item, query, height = 408) {
  invalidate()
  const file = item?.type === 'document'
  $('toggle').hidden = !file
  pane.hidden = !file || !enabled
  resize(!pane.hidden, !pane.hidden ? 492 : height)
  if (pane.hidden) return
  $('filename').textContent = item.name
  $('location').lastElementChild.textContent = item.path.split(/[\\/]/).slice(-2).join('  /  ')
  $('location').title = item.path
  controls(item)
  reading.className = ''
  const loading = el('div', 'empty loading', 'Loading preview…')
  reading.append(loading)
  const id = ticket
  timer = setTimeout(() => load(item, query, id), 65)
}

export function step(item, query, delta) {
  if (pane.hidden || item?.type !== 'document') return
  const n = item.lines.length || item.pages
  if (n < 2) return
  if (item.line) item.line = item.lines[(item.lines.indexOf(item.line) + delta + n) % n]
  else item.page = (item.page + delta + n) % n
  showPreview(item, query)
}

export function toggle(item, query) {
  enabled = !enabled
  $('toggle').setAttribute('aria-pressed', String(enabled))
  showPreview(item, query)
}
