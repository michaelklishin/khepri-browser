import { fetchTreeExport, KhepriTreeNode, escapeHtml } from './api'

interface TreeState {
  expanded: Set<string>
  selected: string | null
}

const state: TreeState = {
  expanded: new Set(['']),
  selected: null
}

function buildTreeStructure(nodes: KhepriTreeNode[]): Map<string, KhepriTreeNode[]> {
  const childrenMap = new Map<string, KhepriTreeNode[]>()

  for (const node of nodes) {
    const parentPath = node.path.slice(0, -1).join('/')
    if (!childrenMap.has(parentPath)) {
      childrenMap.set(parentPath, [])
    }
    childrenMap.get(parentPath)!.push(node)
  }

  for (const children of childrenMap.values()) {
    children.sort((a, b) => {
      const aName = a.path[a.path.length - 1] || ''
      const bName = b.path[b.path.length - 1] || ''
      return aName.localeCompare(bName)
    })
  }

  return childrenMap
}

function renderTreeNode(
  node: KhepriTreeNode,
  childrenMap: Map<string, KhepriTreeNode[]>,
  onSelect: (node: KhepriTreeNode) => void
): string {
  const pathKey = node.path.join('/')
  const name = node.path[node.path.length - 1] || '/'
  const children = childrenMap.get(pathKey) || []
  const hasChildren = children.length > 0
  const isExpanded = state.expanded.has(pathKey)
  const isSelected = state.selected === pathKey

  let nodeClass = 'tree-text-node'
  if (hasChildren) {
    nodeClass += isExpanded ? ' expanded' : ' collapsed'
  } else {
    nodeClass += ' leaf'
  }
  if (isSelected) {
    nodeClass += ' bg-primary text-white'
  }

  const payloadIndicator = node.has_payload
    ? '<span class="badge bg-success ms-2">data</span>'
    : ''

  let html = `
    <div class="${nodeClass}" data-path="${escapeHtml(pathKey)}">
      <span class="node-icon"></span>
      <span class="node-name">${escapeHtml(name)}</span>
      ${payloadIndicator}
    </div>
  `

  if (hasChildren && isExpanded) {
    html += '<div class="node-children">'
    for (const child of children) {
      html += renderTreeNode(child, childrenMap, onSelect)
    }
    html += '</div>'
  }

  return html
}

function renderNodeDetails(node: KhepriTreeNode): string {
  let payloadHtml = ''
  if (node.has_payload && node.payload) {
    payloadHtml = `
      <div class="mt-3">
        <h6>Payload</h6>
        <div class="payload-content">${escapeHtml(node.payload)}</div>
      </div>
    `
  }

  const childrenHtml = node.children.length > 0
    ? `
      <div class="mt-3">
        <h6>Children (${node.children.length})</h6>
        <ul class="list-unstyled">
          ${node.children.map(c => `<li><code>${escapeHtml(c)}</code></li>`).join('')}
        </ul>
      </div>
    `
    : ''

  return `
    <div class="node-details">
      <h5>${escapeHtml(node.path_string)}</h5>
      <table class="table table-sm">
        <tbody>
          <tr><th>Path</th><td><code>${escapeHtml(node.path_string)}</code></td></tr>
          <tr><th>Has Data</th><td>${node.has_payload ? '<span class="badge bg-success">Yes</span>' : '<span class="badge bg-secondary">No</span>'}</td></tr>
          <tr><th>Payload Version</th><td>${node.payload_version}</td></tr>
          <tr><th>Child List Version</th><td>${node.child_list_version}</td></tr>
        </tbody>
      </table>
      ${payloadHtml}
      ${childrenHtml}
    </div>
  `
}

export async function renderTreeView(container: HTMLElement, initialPath?: string) {
  container.innerHTML = `
    <div class="loading-spinner">
      <div class="spinner-border text-primary" role="status">
        <span class="visually-hidden">Loading...</span>
      </div>
    </div>
  `

  try {
    const nodes = await fetchTreeExport()

    const childrenMap = buildTreeStructure(nodes)
    const nodeMap = new Map<string, KhepriTreeNode>()
    for (const node of nodes) {
      nodeMap.set(node.path.join('/'), node)
    }

    const rootNodes = childrenMap.get('') || []

    function render() {
      const selectedNode = state.selected ? nodeMap.get(state.selected) : null

      let treeHtml = '<div class="tree-text-root">'
      for (const node of rootNodes) {
        treeHtml += renderTreeNode(node, childrenMap, selectNode)
      }
      treeHtml += '</div>'

      const detailsHtml = selectedNode
        ? renderNodeDetails(selectedNode)
        : '<div class="text-muted">Select a node to view details</div>'

      container.innerHTML = `
        <div class="row">
          <div class="col-md-6">
            <div class="card">
              <div class="card-header">
                <i class="bi bi-diagram-3"></i> Tree Structure
                <span class="badge bg-secondary ms-2">${nodes.length} nodes</span>
              </div>
              <div class="card-body" style="max-height: calc(100vh - 200px); overflow: auto;">
                ${treeHtml}
              </div>
            </div>
          </div>
          <div class="col-md-6">
            <div class="card">
              <div class="card-header">
                <i class="bi bi-info-circle"></i> Node Details
              </div>
              <div class="card-body">
                ${detailsHtml}
              </div>
            </div>
          </div>
        </div>
      `

      container.querySelectorAll('.tree-text-node').forEach(el => {
        el.addEventListener('click', (e) => {
          e.stopPropagation()
          const path = (el as HTMLElement).dataset.path!
          toggleNode(path)
        })
      })
    }

    function toggleNode(path: string) {
      const node = nodeMap.get(path)
      if (!node) return

      const children = childrenMap.get(path) || []
      if (children.length > 0) {
        if (state.expanded.has(path)) {
          state.expanded.delete(path)
        } else {
          state.expanded.add(path)
        }
      }

      state.selected = path
      render()
    }

    function selectNode(node: KhepriTreeNode) {
      state.selected = node.path.join('/')
      render()
    }

    if (initialPath) {
      const parts = initialPath.split('/')
      let currentPath = ''
      for (const part of parts) {
        if (currentPath) {
          currentPath += '/' + part
        } else {
          currentPath = part
        }
        state.expanded.add(currentPath)
      }
      state.selected = initialPath
    }

    render()
  } catch (error) {
    container.innerHTML = `
      <div class="alert alert-danger">
        <i class="bi bi-exclamation-triangle"></i>
        Error loading tree: ${escapeHtml((error as Error).message)}
      </div>
    `
  }
}
