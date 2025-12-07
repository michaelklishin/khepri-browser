import * as d3 from 'd3'
import { fetchD3Tree, D3TreeNode, escapeHtml } from './api'

interface HierarchyNode extends d3.HierarchyPointNode<D3TreeNode> {
  x0?: number
  y0?: number
  _children?: HierarchyNode[]
}

export async function renderVisualTree(container: HTMLElement) {
  container.innerHTML = `
    <div class="row">
      <div class="col-12">
        <div class="card">
          <div class="card-header d-flex justify-content-between align-items-center">
            <span><i class="bi bi-diagram-3"></i> Visual Tree Browser</span>
            <div class="btn-group btn-group-sm">
              <button class="btn btn-outline-secondary" id="zoom-in"><i class="bi bi-zoom-in"></i></button>
              <button class="btn btn-outline-secondary" id="zoom-out"><i class="bi bi-zoom-out"></i></button>
              <button class="btn btn-outline-secondary" id="zoom-reset"><i class="bi bi-arrows-fullscreen"></i></button>
            </div>
          </div>
          <div class="card-body p-0">
            <div id="tree-container">
              <div class="loading-spinner">
                <div class="spinner-border text-primary" role="status">
                  <span class="visually-hidden">Loading...</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
    <div class="row mt-3">
      <div class="col-12">
        <div class="card" id="node-details-card" style="display: none;">
          <div class="card-header">
            <i class="bi bi-info-circle"></i> Node Details
          </div>
          <div class="card-body" id="node-details-content">
          </div>
        </div>
      </div>
    </div>
  `

  try {
    const data = await fetchD3Tree()
    renderD3Tree(data.tree)
  } catch (error) {
    const treeContainer = document.getElementById('tree-container')!
    treeContainer.innerHTML = `
      <div class="alert alert-danger m-3">
        <i class="bi bi-exclamation-triangle"></i>
        Error loading tree: ${escapeHtml((error as Error).message)}
      </div>
    `
  }
}

function renderD3Tree(data: D3TreeNode) {
  const treeContainer = document.getElementById('tree-container')!
  treeContainer.innerHTML = ''

  const margin = { top: 20, right: 120, bottom: 20, left: 120 }
  const width = treeContainer.clientWidth - margin.left - margin.right
  const height = Math.max(600, treeContainer.clientHeight) - margin.top - margin.bottom

  const svg = d3.select(treeContainer)
    .append('svg')
    .attr('id', 'tree-svg')
    .attr('width', width + margin.left + margin.right)
    .attr('height', height + margin.top + margin.bottom)

  const g = svg.append('g')
    .attr('transform', `translate(${margin.left},${margin.top})`)

  const zoom = d3.zoom<SVGSVGElement, unknown>()
    .scaleExtent([0.1, 3])
    .on('zoom', (event) => {
      g.attr('transform', event.transform)
    })

  svg.call(zoom)

  document.getElementById('zoom-in')?.addEventListener('click', () => {
    svg.transition().call(zoom.scaleBy, 1.3)
  })

  document.getElementById('zoom-out')?.addEventListener('click', () => {
    svg.transition().call(zoom.scaleBy, 0.7)
  })

  document.getElementById('zoom-reset')?.addEventListener('click', () => {
    svg.transition().call(zoom.transform, d3.zoomIdentity.translate(margin.left, margin.top))
  })

  const treemap = d3.tree<D3TreeNode>().size([height, width])

  const root = d3.hierarchy(data) as HierarchyNode
  root.x0 = height / 2
  root.y0 = 0

  const allNodes = root.descendants()
  if (allNodes.length > 50) {
    allNodes.forEach((d: HierarchyNode) => {
      if (d.depth > 1 && d.children) {
        d._children = d.children as HierarchyNode[]
        d.children = undefined
      }
    })
  }

  let i = 0
  const duration = 750

  function update(source: HierarchyNode) {
    const treeData = treemap(root)
    const nodes = treeData.descendants() as HierarchyNode[]
    const links = treeData.links()

    const maxDepth = d3.max(nodes, d => d.depth) || 1
    const depthWidth = Math.min(180, width / (maxDepth + 1))
    nodes.forEach(d => {
      d.y = d.depth * depthWidth
    })

    const node = g.selectAll<SVGGElement, HierarchyNode>('g.node')
      .data(nodes, d => d.data.path || String(++i))

    const nodeEnter = node.enter().append('g')
      .attr('class', d => `node tree-node${d.data.has_payload ? ' has-payload' : ''}`)
      .attr('transform', `translate(${source.y0 || 0},${source.x0 || 0})`)
      .on('click', (_event, d) => {
        if (d.children) {
          d._children = d.children as HierarchyNode[]
          d.children = undefined
        } else if (d._children) {
          d.children = d._children
          d._children = undefined
        }
        update(d)
        showNodeDetails(d.data)
      })

    nodeEnter.append('circle')
      .attr('r', 1e-6)

    nodeEnter.append('text')
      .attr('dy', '.35em')
      .attr('x', d => (d.children || d._children) ? -13 : 13)
      .attr('text-anchor', d => (d.children || d._children) ? 'end' : 'start')
      .text(d => d.data.name)

    const nodeUpdate = nodeEnter.merge(node)

    nodeUpdate.transition()
      .duration(duration)
      .attr('transform', d => `translate(${d.y},${d.x})`)

    nodeUpdate.select('circle')
      .attr('r', 8)
      .attr('class', d => d._children ? 'has-children' : '')

    nodeUpdate.select('text')
      .attr('x', d => (d.children || d._children) ? -13 : 13)
      .attr('text-anchor', d => (d.children || d._children) ? 'end' : 'start')

    const nodeExit = node.exit<HierarchyNode>().transition()
      .duration(duration)
      .attr('transform', `translate(${source.y},${source.x})`)
      .remove()

    nodeExit.select('circle')
      .attr('r', 1e-6)

    nodeExit.select('text')
      .style('fill-opacity', 1e-6)

    const link = g.selectAll<SVGPathElement, d3.HierarchyPointLink<D3TreeNode>>('path.link')
      .data(links, d => d.target.data.path)

    const linkEnter = link.enter().insert('path', 'g')
      .attr('class', 'link tree-link')
      .attr('d', () => {
        const o = { x: source.x0 || 0, y: source.y0 || 0 }
        return diagonal({ source: o, target: o })
      })

    linkEnter.merge(link).transition()
      .duration(duration)
      .attr('d', d => diagonal(d as { source: { x: number, y: number }, target: { x: number, y: number } }))

    link.exit().transition()
      .duration(duration)
      .attr('d', () => {
        const o = { x: source.x, y: source.y }
        return diagonal({ source: o, target: o })
      })
      .remove()

    nodes.forEach(d => {
      d.x0 = d.x
      d.y0 = d.y
    })
  }

  function diagonal(d: { source: { x: number, y: number }, target: { x: number, y: number } }): string {
    return `M${d.source.y},${d.source.x}
            C${(d.source.y + d.target.y) / 2},${d.source.x}
             ${(d.source.y + d.target.y) / 2},${d.target.x}
             ${d.target.y},${d.target.x}`
  }

  update(root)
}

function showNodeDetails(node: D3TreeNode) {
  const card = document.getElementById('node-details-card')!
  const content = document.getElementById('node-details-content')!

  card.style.display = 'block'

  let payloadHtml = ''
  if (node.has_payload && node.payload) {
    payloadHtml = `
      <div class="mt-3">
        <h6>Payload</h6>
        <div class="payload-content">${escapeHtml(node.payload)}</div>
      </div>
    `
  }

  const childrenHtml = node.children && node.children.length > 0
    ? `
      <div class="mt-3">
        <h6>Children (${node.children.length})</h6>
        <ul class="list-unstyled">
          ${node.children.map(c => `<li><code>${escapeHtml(c.name)}</code></li>`).join('')}
        </ul>
      </div>
    `
    : ''

  content.innerHTML = `
    <h5>${escapeHtml(node.path)}</h5>
    <table class="table table-sm">
      <tbody>
        <tr><th>Name</th><td><code>${escapeHtml(node.name)}</code></td></tr>
        <tr><th>Path</th><td><code>${escapeHtml(node.path)}</code></td></tr>
        <tr><th>Has Data</th><td>${node.has_payload ? '<span class="badge bg-success">Yes</span>' : '<span class="badge bg-secondary">No</span>'}</td></tr>
        <tr><th>Payload Version</th><td>${node.payload_version}</td></tr>
        <tr><th>Child List Version</th><td>${node.child_list_version}</td></tr>
      </tbody>
    </table>
    ${payloadHtml}
    ${childrenHtml}
  `
}
