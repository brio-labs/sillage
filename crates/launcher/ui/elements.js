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
export function row(item, index) {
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
  if (item.detail) info.append(el('small', '', item.detail))
  node.append(info)
  if (item.pinned) node.append(svg('pin'))
  if (item.meta) node.append(el('span', 'meta', item.meta))
  return node
}
