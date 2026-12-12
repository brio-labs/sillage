const {invoke} = window.__TAURI__.core
export const $ = id => document.getElementById(id)
export function el(tag, css = '', text) {
  const element = document.createElement(tag)
  element.className = css
  if (text !== undefined) element.textContent = text
  return element
}
export function svg(icon) {
  const ns = 'http://www.w3.org/2000/svg'
  const result = document.createElementNS(ns, 'svg')
  const use = document.createElementNS(ns, 'use')
  use.setAttribute('href', '#' + icon)
  result.append(use)
  result.setAttribute('aria-hidden', 'true')
  return result
}
export function keys(...labels) {
  return labels.map(label => {
    const cap = el('kbd')
    cap.append(label === 'Enter' ? svg('enter') : label)
    return cap
  })
}
export function button(name, icon, click) {
  const button = el('button')
  button.title = name
  button.setAttribute('aria-label', name)
  button.append(svg(icon))
  button.onclick = click
  return button
}

const icons = new Map()
const visible = new IntersectionObserver(records => {
  for (const {target, isIntersecting} of records) {
    if (!isIntersecting) continue
    visible.unobserve(target)
    const id = Number(target.dataset.id)
    if (!icons.has(id)) icons.set(id, invoke('icon', {id}).catch(() => null))
    icons.get(id).then(src => {
      if (!src || !target.isConnected) return
      const img = new Image()
      img.alt = ''
      img.onload = () => {target.className = 'tile native'; target.replaceChildren(img)}
      img.src = src
    })
  }
})
export function clearRows() {
  visible.disconnect()
  $('results').replaceChildren()
}
function excerpt(text, query) {
  const node = el('small')
  // Only literal words are highlighted. Document text is never interpreted as HTML.
  const terms = query.match(/[\p{L}\p{N}]+/gu)
  if (!terms) { node.textContent = text; return node }
  const pattern = new RegExp(terms.join('|'), 'giu')
  let from = 0
  for (const match of text.matchAll(pattern)) {
    if (!from && match.index > 50) { node.append('…'); from = match.index - 28 }
    node.append(text.slice(from, match.index), el('mark','',match[0]))
    from = match.index + match[0].length
  }
  node.append(text.slice(from))
  return node
}
export function row(item, index, query) {
  const node = el('div', 'row ' + item.type)
  node.id = 'row-' + index
  node.setAttribute('role', 'option')
  if (item.path) node.title = item.path
  if (item.type !== 'answer') {
    const icon = el('i', 'tile ' + (item.color || 'violet'))
    icon.append(svg(item.icon || 'grid'))
    if (item.type === 'app') {
      icon.dataset.id = item.id
      visible.observe(icon)
    }
    node.append(icon)
  }
  const info = el('div', 'info')
  info.append(el('div', '', item.name))
  if (item.detail) info.append(item.type === 'document' ? excerpt(item.detail, query) : el('small', '', item.detail))
  node.append(info)
  if (item.pinned) node.append(svg('pin'))
  if (item.meta) node.append(el('span', 'meta', item.meta))
  return node
}
