export interface KhepriTreeNode {
  path: string[]
  path_string: string
  payload_version: number
  child_list_version: number
  has_payload: boolean
  payload?: string
  children: string[]
}

export interface TreeListResponse {
  root: KhepriTreeNode
  nodes: KhepriTreeNode[]
  total: number
}

export interface TreeNodeResponse {
  node: KhepriTreeNode
}

export interface D3TreeNode {
  name: string
  path: string
  has_payload: boolean
  payload_version: number
  child_list_version: number
  payload?: string
  children: D3TreeNode[]
}

export interface D3TreeResponse {
  tree: D3TreeNode
}

export interface KhepriProjectionInfo {
  name: string
  pattern: string
  ets_table: string
}

export interface ProjectionsListResponse {
  projections: KhepriProjectionInfo[]
  total: number
}

export interface EtsTableInfo {
  name: string
  table_type: string
  size: number
  memory_bytes: number
  owner: string
  protection: string
}

export interface ProjectionInfoResponse {
  info: EtsTableInfo
}

export interface ProjectionEntry {
  index: number
  entry: string
}

export interface ProjectionContentsResponse {
  projection_name: string
  entries: ProjectionEntry[]
  total: number
}

export interface KhepriStoreInfo {
  store_id: string
  members: string[]
  leader?: string
}

export interface StoreInfoResponse {
  info: KhepriStoreInfo
}

export interface ApiError {
  error: string
}

export async function fetchTreeList(path?: string): Promise<TreeListResponse> {
  const url = path ? `/api/v1/tree/list?path=${encodeURIComponent(path)}` : '/api/v1/tree/list'
  const response = await fetch(url)
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchTreeNode(path: string): Promise<TreeNodeResponse> {
  const response = await fetch(`/api/v1/tree/node/${encodeURIComponent(path)}`)
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchD3Tree(): Promise<D3TreeResponse> {
  const response = await fetch('/api/v1/tree/d3')
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchTreeExport(): Promise<KhepriTreeNode[]> {
  const response = await fetch('/api/v1/tree/export')
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchProjectionsList(): Promise<ProjectionsListResponse> {
  const response = await fetch('/api/v1/projections/list')
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchProjectionInfo(name: string): Promise<ProjectionInfoResponse> {
  const response = await fetch(`/api/v1/projections/${encodeURIComponent(name)}`)
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchProjectionContents(name: string): Promise<ProjectionContentsResponse> {
  const response = await fetch(`/api/v1/projections/${encodeURIComponent(name)}/contents`)
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export async function fetchStoreInfo(): Promise<StoreInfoResponse> {
  const response = await fetch('/api/v1/store/info')
  if (!response.ok) {
    const error: ApiError = await response.json()
    throw new Error(error.error)
  }
  return response.json()
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KiB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MiB`
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GiB`
}

export function escapeHtml(str: string): string {
  const div = document.createElement('div')
  div.textContent = str
  return div.innerHTML
}
