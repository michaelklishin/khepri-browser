import {
  fetchProjectionsList,
  fetchProjectionInfo,
  fetchProjectionContents,
  escapeHtml,
  formatBytes
} from './api'

export async function renderProjectionsList(container: HTMLElement) {
  container.innerHTML = `
    <div class="loading-spinner">
      <div class="spinner-border text-primary" role="status">
        <span class="visually-hidden">Loading...</span>
      </div>
    </div>
  `

  try {
    const data = await fetchProjectionsList()

    if (data.projections.length === 0) {
      container.innerHTML = `
        <div class="alert alert-info">
          <i class="bi bi-info-circle"></i>
          No Khepri projections found.
        </div>
      `
      return
    }

    const rows = data.projections.map(p => `
      <tr>
        <td><a href="/projections/${encodeURIComponent(p.name)}">${escapeHtml(p.name)}</a></td>
        <td><code>${escapeHtml(p.ets_table)}</code></td>
      </tr>
    `).join('')

    container.innerHTML = `
      <div class="card">
        <div class="card-header">
          <i class="bi bi-table"></i> Khepri Projections
          <span class="badge bg-secondary ms-2">${data.total}</span>
        </div>
        <div class="card-body">
          <table class="table table-hover">
            <thead>
              <tr>
                <th>Name</th>
                <th>ETS Table</th>
              </tr>
            </thead>
            <tbody>
              ${rows}
            </tbody>
          </table>
        </div>
      </div>
    `
  } catch (error) {
    container.innerHTML = `
      <div class="alert alert-danger">
        <i class="bi bi-exclamation-triangle"></i>
        Error loading projections: ${escapeHtml((error as Error).message)}
      </div>
    `
  }
}

export async function renderProjectionDetails(container: HTMLElement, name: string) {
  container.innerHTML = `
    <div class="loading-spinner">
      <div class="spinner-border text-primary" role="status">
        <span class="visually-hidden">Loading...</span>
      </div>
    </div>
  `

  try {
    const [infoData, contentsData] = await Promise.all([
      fetchProjectionInfo(name),
      fetchProjectionContents(name)
    ])

    const info = infoData.info

    const entriesRows = contentsData.entries.map(e => `
      <tr>
        <td class="text-end">${e.index}</td>
        <td class="table-entry">${escapeHtml(e.entry)}</td>
      </tr>
    `).join('')

    container.innerHTML = `
      <nav aria-label="breadcrumb">
        <ol class="breadcrumb">
          <li class="breadcrumb-item"><a href="/projections">Projections</a></li>
          <li class="breadcrumb-item active">${escapeHtml(name)}</li>
        </ol>
      </nav>

      <div class="card mb-3">
        <div class="card-header">
          <i class="bi bi-info-circle"></i> Projection Info
        </div>
        <div class="card-body">
          <table class="table table-sm">
            <tbody>
              <tr><th>Name</th><td>${escapeHtml(info.name)}</td></tr>
              <tr><th>Type</th><td><code>${escapeHtml(info.table_type)}</code></td></tr>
              <tr><th>Size</th><td>${info.size} entries</td></tr>
              <tr><th>Memory</th><td>${formatBytes(info.memory_bytes)}</td></tr>
              <tr><th>Owner</th><td><code>${escapeHtml(info.owner)}</code></td></tr>
              <tr><th>Protection</th><td><code>${escapeHtml(info.protection)}</code></td></tr>
            </tbody>
          </table>
        </div>
      </div>

      <div class="card">
        <div class="card-header">
          <i class="bi bi-list-ol"></i> Contents
          <span class="badge bg-secondary ms-2">${contentsData.total} entries</span>
        </div>
        <div class="card-body" style="max-height: calc(100vh - 400px); overflow: auto;">
          ${contentsData.entries.length === 0
            ? '<p class="text-muted">No entries in this projection.</p>'
            : `
              <table class="table table-sm table-hover">
                <thead>
                  <tr>
                    <th style="width: 60px">#</th>
                    <th>Entry</th>
                  </tr>
                </thead>
                <tbody>
                  ${entriesRows}
                </tbody>
              </table>
            `
          }
        </div>
      </div>
    `
  } catch (error) {
    container.innerHTML = `
      <nav aria-label="breadcrumb">
        <ol class="breadcrumb">
          <li class="breadcrumb-item"><a href="/projections">Projections</a></li>
          <li class="breadcrumb-item active">${escapeHtml(name)}</li>
        </ol>
      </nav>
      <div class="alert alert-danger">
        <i class="bi bi-exclamation-triangle"></i>
        Error loading projection: ${escapeHtml((error as Error).message)}
      </div>
    `
  }
}
