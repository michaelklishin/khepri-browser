import { renderTreeView } from './tree-view'
import { renderVisualTree } from './visual-tree'
import { renderProjectionsList, renderProjectionDetails } from './projections'

function updateNavigation(page: string) {
  document.querySelectorAll('.navbar-nav .nav-link').forEach(el => {
    el.classList.remove('active')
  })
  const activeNav = document.getElementById(`nav-${page}`)
  if (activeNav) {
    activeNav.classList.add('active')
  }
}

async function router() {
  const path = window.location.pathname
  const app = document.getElementById('app')!

  if (path === '/' || path.startsWith('/tree')) {
    updateNavigation('tree')
    const treePath = path === '/' ? undefined : path.replace('/tree/', '').replace('/tree', '')
    await renderTreeView(app, treePath || undefined)
  } else if (path === '/visual') {
    updateNavigation('visual')
    await renderVisualTree(app)
  } else if (path === '/projections') {
    updateNavigation('projections')
    await renderProjectionsList(app)
  } else if (path.startsWith('/projections/')) {
    updateNavigation('projections')
    const name = decodeURIComponent(path.replace('/projections/', ''))
    await renderProjectionDetails(app, name)
  } else {
    updateNavigation('tree')
    await renderTreeView(app)
  }
}

window.addEventListener('popstate', router)

document.addEventListener('click', (e) => {
  const target = e.target as HTMLElement
  const link = target.closest('a')
  if (link && link.href.startsWith(window.location.origin) && !link.hasAttribute('data-external')) {
    e.preventDefault()
    window.history.pushState({}, '', link.href)
    router()
  }
})

router()
