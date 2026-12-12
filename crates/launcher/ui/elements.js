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
const iconLimit = 48
const visible = new IntersectionObserver(records => {
  for (const {target, isIntersecting} of records) {
    if (!isIntersecting) continue
    visible.unobserve(target)
    const id = Number(target.dataset.id)
    if (!icons.has(id)) {
      if (icons.size >= iconLimit) icons.delete(icons.keys().next().value)
      icons.set(id, invoke('icon', {id}).catch(() => null))
    }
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
const fold = word => word.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase()

// Preserve the original spelling, including accents. Never parse document HTML.
export function highlight(node, text, query, compact = false) {
  node.replaceChildren()
  const terms = fold(query).match(/[\p{L}\p{N}]+/gu)
  if (!terms) { node.textContent = text; return node }
  const last = terms.pop()
  let from = 0
  for (const match of text.matchAll(/[\p{L}\p{N}\p{M}]+/gu)) {
    const word = fold(match[0])
    if (!terms.includes(word) && !word.startsWith(last)) continue
    if (compact && !from && match.index > 50) { node.append('…'); from = match.index - 28 }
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
  if (item.detail) info.append(item.type === 'document' ? highlight(el('small'), item.detail, query, true) : el('small', '', item.detail))
  node.append(info)
  if (item.pinned) node.append(svg('pin'))
  if (index < 9) node.append(el('kbd','ordinal', String(index + 1)))
  if (!item.meta && item.type !== 'answer') node.append(svg('forward'))
  if (item.meta) node.append(el('span', 'meta', item.meta))
  return node
}
