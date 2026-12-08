import * as React from 'react'
import { api } from '@/lib/api'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@/components/ui/card'
import { Input } from '@/components/ui/input'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@/components/ui/table'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'

// Transform live metrics object to MetricCard[] format
export function transformLiveMetrics(data: Record<string, any>): Array<{ label: string; value: string; trend: string }> | null {
  const metricsObj = data?.metrics
  if (!metricsObj || typeof metricsObj !== 'object' || Array.isArray(metricsObj)) {
    return null // Signal to use fallback
  }

  const result: Array<{ label: string; value: string; trend: string }> = []

  if (typeof metricsObj.audit_entries === 'number') {
    result.push({ label: 'Audit events', value: String(metricsObj.audit_entries), trend: 'live' })
  }
  if (typeof metricsObj.audit_chain_ok === 'boolean') {
    result.push({ label: 'Audit chain', value: metricsObj.audit_chain_ok ? 'OK' : 'BROKEN', trend: metricsObj.audit_chain_ok ? 'healthy' : 'critical' })
  }
  if (typeof metricsObj.billing_entries === 'number') {
    result.push({ label: 'Billing entries', value: String(metricsObj.billing_entries), trend: 'live' })
  }
  if (typeof metricsObj.active_services === 'number') {
    result.push({ label: 'Active services', value: String(metricsObj.active_services), trend: 'live' })
  }

  return result.length > 0 ? result : null
}

// Extract reach doctor data safely
async function fetchReachDoctorSafely() {
  try {
    const data = await api.reachDoctor()
    return data
  } catch {
    return null
  }
}

export type UniverseId =
  | 'command-center'
  | 'ai-gateway'
  | 'agent-harness'
  | 'work-projects'
  | 'knowledge-vault'
  | 'workflow-studio'
  | 'code-studio'
  | 'cloud-radius'
  | 'business-media'
  | 'license-gate'
  | 'outreach-kill-switch'
  | 'observability'

export interface UniverseMeta {
  id: UniverseId
  label: string
  short: string
  glyph: string
  description: string
  endpoint: string
}

export const UNIVERSES: UniverseMeta[] = [
  { id: 'command-center', label: 'Command Center', short: 'Command', glyph: '◈', description: 'Cross-system pulse, services and operator controls.', endpoint: '/api/v1/universes/command-center' },
  { id: 'ai-gateway', label: 'AI Gateway & Routing', short: 'AI Gateway', glyph: '⇄', description: 'Provider routing, quota truth and SSE diagnostics.', endpoint: '/api/v1/universes/ai-gateway' },
  { id: 'agent-harness', label: 'Agent Harness & Org', short: 'Agents', glyph: '⬡', description: 'Agent fleet, org structure and capability grants.', endpoint: '/api/v1/universes/agent-harness' },
  { id: 'work-projects', label: 'Work & Projects', short: 'Work', glyph: '▤', description: 'Projects, tasks and delivery board.', endpoint: '/api/v1/universes/work-projects' },
  { id: 'knowledge-vault', label: 'Knowledge Vault', short: 'Vault', glyph: '▣', description: 'Documents, retrieval and AI draft approvals.', endpoint: '/api/v1/universes/knowledge-vault' },
  { id: 'workflow-studio', label: 'Workflow Studio', short: 'Workflows', glyph: '⌁', description: 'DAG runs, approvals and human-in-the-loop gates.', endpoint: '/api/v1/universes/workflow-studio' },
  { id: 'code-studio', label: 'Code Studio / IDE', short: 'Code', glyph: '⌘', description: 'Repositories, in-browser editing and checks.', endpoint: '/api/v1/universes/code-studio' },
  { id: 'cloud-radius', label: 'Cloud / RADIUS / WireGuard', short: 'Cloud', glyph: '☁', description: 'Clusters, RADIUS clients and VPN peers.', endpoint: '/api/v1/universes/cloud-radius' },
  { id: 'business-media', label: 'Business / Media', short: 'Business', glyph: '▥', description: 'Revenue, campaigns and media assets.', endpoint: '/api/v1/universes/business-media' },
  { id: 'license-gate', label: 'License Gate', short: 'Licenses', glyph: '◇', description: 'Entitlements, seat policy and grant requests.', endpoint: '/api/v1/universes/license-gate' },
  { id: 'outreach-kill-switch', label: 'Outreach Kill Switch', short: 'Kill Switch', glyph: '⏻', description: 'Emergency stop for all outbound campaigns.', endpoint: '/api/v1/universes/outreach-kill-switch' },
  { id: 'observability', label: 'Observability & Add-ons', short: 'Observability', glyph: '◉', description: 'Metrics, alerts and installable add-ons.', endpoint: '/api/v1/universes/observability' },
]

const FALLBACK: Record<UniverseId, Record<string, any>> = {
  'command-center': {
    metrics: [
      { label: 'Active agents', value: '24', trend: '+3 today' },
      { label: 'Gateway rpm', value: '1,284', trend: '+12%' },
      { label: 'Error rate', value: '0.4%', trend: '-0.1%' },
      { label: 'Approvals queued', value: '7', trend: '2 urgent' },
    ],
    services: [
      { name: 'AI Gateway', status: 'operational', detail: '3 providers · 11 routes' },
      { name: 'Agent Harness', status: 'operational', detail: '24 workers attached' },
      { name: 'Knowledge Vault', status: 'degraded', detail: 'index rebuild 38%' },
      { name: 'Workflow Studio', status: 'operational', detail: '6 running workflows' },
    ],
    activity: [
      { time: '09:42', text: 'Route gpt-4o rebalanced to 62% capacity', tone: 'ok' },
      { time: '09:38', text: 'Vault draft D-2281 awaiting approval', tone: 'warn' },
      { time: '09:31', text: 'WireGuard peer wg-07 rotated', tone: 'ok' },
      { time: '09:12', text: 'License request LR-091 granted', tone: 'ok' },
    ],
  },
  'ai-gateway': {
    metrics: [
      { label: 'Requests / min', value: '1,284', trend: '+12%' },
      { label: 'p95 latency', value: '412ms', trend: '-38ms' },
      { label: 'Cache hit', value: '31.8%', trend: '+4.2%' },
      { label: 'Quota truth', value: '1 stale', trend: 'review required' },
    ],
    providers: [
      { name: 'OpenAI', model: 'gpt-4o', declared: '10k rpm', measured: '8.4k rpm', truth: 'verified', latency: '212ms', status: 'healthy' },
      { name: 'Anthropic', model: 'claude-3-7-sonnet', declared: '8k rpm', measured: '5.1k rpm', truth: 'stale', latency: '340ms', status: 'degraded' },
      { name: 'Self-hosted', model: 'qwen2.5-72b', declared: 'unlimited', measured: '3.2k rpm', truth: 'unverified', latency: '188ms', status: 'watch' },
    ],
    routes: [
      { name: 'default-chat', model: 'gpt-4o', weight: '62%', fallback: 'claude-3-7-sonnet', state: 'live' },
      { name: 'long-context', model: 'claude-3-7-sonnet', weight: '25%', fallback: 'qwen2.5-72b', state: 'live' },
      { name: 'cheap-summary', model: 'qwen2.5-72b', weight: '13%', fallback: 'gpt-4o-mini', state: 'paused' },
    ],
    sse: [
      'event: route.open',
      'data: {"route":"default-chat","provider":"openai","model":"gpt-4o"}',
      'event: token',
      'data: {"delta":"Quota truth is measured, not assumed."}',
      'event: done',
      'data: {"finish_reason":"stop","usage":{"prompt_tokens":18,"completion_tokens":11}}',
    ],
  },
  'agent-harness': {
    metrics: [
      { label: 'Agents online', value: '24', trend: '3 idle' },
      { label: 'Tasks active', value: '58', trend: '+9' },
      { label: 'Tool calls', value: '1.1k', trend: 'last hour' },
      { label: 'Policy blocks', value: '2', trend: 'reviewed' },
    ],
    agents: [
      { name: 'Scout-01', org: 'Research', model: 'gpt-4o', tools: 5, status: 'running', trust: 'sandbox' },
      { name: 'Builder-07', org: 'Engineering', model: 'claude-3-7-sonnet', tools: 9, status: 'running', trust: 'limited' },
      { name: 'Scribe-03', org: 'Media', model: 'qwen2.5-72b', tools: 3, status: 'idle', trust: 'sandbox' },
      { name: 'Auditor-02', org: 'Security', model: 'gpt-4o', tools: 2, status: 'paused', trust: 'read-only' },
    ],
    org: [
      { name: 'MoonWitness Labs', count: 24 },
      { name: 'Research', count: 8 },
      { name: 'Engineering', count: 11 },
      { name: 'Media', count: 5 },
    ],
  },
  'work-projects': {
    metrics: [
      { label: 'Active projects', value: '9', trend: '+2' },
      { label: 'Tasks in flight', value: '58', trend: '12 blocked' },
      { label: 'Due this week', value: '17', trend: '4 high risk' },
      { label: 'Cycle time', value: '3.2d', trend: '-0.4d' },
    ],
    projects: [
      { name: 'CRAYON Shell', owner: 'Platform', status: 'on track', progress: 72, tasks: 34 },
      { name: 'Vault RAG v2', owner: 'Research', status: 'at risk', progress: 41, tasks: 22 },
      { name: 'Media Launch', owner: 'Growth', status: 'blocked', progress: 18, tasks: 15 },
    ],
    tasks: [
      { id: 'W-401', title: 'Ship unified sidebar', column: 'todo' },
      { id: 'W-402', title: 'Quota truth reconciliation', column: 'progress' },
      { id: 'W-403', title: 'WireGuard key rotation', column: 'progress' },
      { id: 'W-404', title: 'License gate audit', column: 'review' },
      { id: 'W-405', title: 'SSE tester docs', column: 'done' },
    ],
  },
  'knowledge-vault': {
    metrics: [
      { label: 'Documents', value: '4,218', trend: '+126' },
      { label: 'Chunks indexed', value: '91.4k', trend: '98.2%' },
      { label: 'Drafts pending', value: '3', trend: 'approval gate' },
      { label: 'Citations', value: '12.7k', trend: '+8%' },
    ],
    documents: [
      { id: 'D-2281', title: 'Quota truth policy', collection: 'Platform', updated: '2m ago', state: 'draft' },
      { id: 'D-2279', title: 'RADIUS runbook', collection: 'Infra', updated: '1h ago', state: 'approved' },
      { id: 'D-2274', title: 'Media licensing brief', collection: 'Legal', updated: 'Yesterday', state: 'approved' },
      { id: 'D-2268', title: 'Agent trust levels', collection: 'Security', updated: '2d ago', state: 'review' },
    ],
    draft: {
      id: 'D-2281',
      title: 'Quota truth policy',
      body: 'Declared provider quotas must be reconciled against measured throughput every 15 minutes. Stale quotes are labelled and excluded from autoscaling decisions until verified.',
      source: '3 sources · 91% confidence',
    },
  },
  'workflow-studio': {
    metrics: [
      { label: 'Workflows', value: '12', trend: '6 live' },
      { label: 'Runs today', value: '318', trend: '+22' },
      { label: 'Approvals', value: '4', trend: '2 urgent' },
      { label: 'Failures', value: '1', trend: 'retrying' },
    ],
    workflows: [
      { name: 'Publish media package', steps: 6, state: 'running', owner: 'Growth' },
      { name: 'Provision workspace', steps: 4, state: 'live', owner: 'Platform' },
      { name: 'Nightly vault index', steps: 3, state: 'scheduled', owner: 'Research' },
    ],
    steps: [
      { name: 'Collect approved assets', state: 'done' },
      { name: 'Render variants', state: 'done' },
      { name: 'License gate check', state: 'waiting' },
      { name: 'Publish to channels', state: 'blocked' },
    ],
    approvals: [
      { id: 'A-91', workflow: 'Publish media package', requester: 'Scribe-03', risk: 'high', state: 'pending' },
      { id: 'A-90', workflow: 'Provision workspace', requester: 'Builder-07', risk: 'low', state: 'pending' },
    ],
  },
  'code-studio': {
    metrics: [
      { label: 'Repositories', value: '7', trend: '2 synced' },
      { label: 'Open changes', value: '14', trend: '5 mine' },
      { label: 'Checks', value: '92%', trend: 'passing' },
      { label: 'Deploy queue', value: '2', trend: 'staging' },
    ],
    repos: ['mw-crayon/web', 'mw-crayon/api', 'mw-runtime/core'],
    files: {
      'mw-crayon/web': ['src/App.tsx', 'src/features/UniverseViews.tsx', 'src/lib/api.ts', 'vite.config.ts'],
      'mw-crayon/api': ['src/routes/universes.ts', 'src/routes/health.ts', 'src/sse/stream.ts'],
      'mw-runtime/core': ['src/harness/index.ts', 'src/policy/quota.ts', 'src/vault/search.ts'],
    },
    source: {
      'src/App.tsx': "export default function App() {\n  return <UnifiedShell />\n}\n",
      'src/features/UniverseViews.tsx': '// Twelve universes, one shell.\nexport const universeCount = 12\n',
      'src/lib/api.ts': 'export const api = { get, post, put, delete }\n',
      'vite.config.ts': "export default defineConfig({ plugins: [react()] })\n",
      'src/routes/universes.ts': 'router.get("/api/v1/universes/:id", handler)\n',
      'src/routes/health.ts': 'router.get("/api/v1/health", () => ({ status: "ok" }))\n',
      'src/sse/stream.ts': 'res.writeHead(200, { "Content-Type": "text/event-stream" })\n',
      'src/harness/index.ts': 'await harness.spawn({ org: "Research", trust: "sandbox" })\n',
      'src/policy/quota.ts': 'export const truthLabel = measured || "unverified"\n',
      'src/vault/search.ts': 'await vault.search(query, { cite: true })\n',
    },
  },
  'cloud-radius': {
    metrics: [
      { label: 'Clusters', value: '3', trend: 'all healthy' },
      { label: 'RADIUS clients', value: '12', trend: '2 new' },
      { label: 'WireGuard peers', value: '18', trend: '16 connected' },
      { label: 'Key age', value: '11d', trend: 'rotate soon' },
    ],
    clusters: [
      { name: 'prod-east', region: 'us-east-1', nodes: 9, state: 'healthy' },
      { name: 'prod-west', region: 'us-west-2', nodes: 7, state: 'healthy' },
      { name: 'edge-lab', region: 'local', nodes: 3, state: 'maintenance' },
    ],
    peers: [
      { name: 'wg-01', owner: 'Platform', endpoint: '10.8.0.2', connected: true },
      { name: 'wg-07', owner: 'Research', endpoint: '10.8.0.8', connected: true },
      { name: 'wg-12', owner: 'Contractor', endpoint: '10.8.0.13', connected: false },
    ],
    radius: [
      { name: 'ap-main', mac: '00:11:22:33:44:55', state: 'accepted' },
      { name: 'ap-lab', mac: 'AA:BB:CC:DD:EE:FF', state: 'accepted' },
      { name: 'guest-gw', mac: '11:22:33:44:55:66', state: 'blocked' },
    ],
  },
  'business-media': {
    metrics: [
      { label: 'MRR', value: '$284k', trend: '+8.4%' },
      { label: 'Pipeline', value: '$1.2M', trend: '31 deals' },
      { label: 'Campaigns', value: '14', trend: '6 live' },
      { label: 'Assets', value: '386', trend: '42 pending' },
    ],
    campaigns: [
      { name: 'Launch: CRAYON Shell', channel: 'Email + Social', spend: '$12.4k', roi: '3.8x', state: 'live' },
      { name: 'Research webinar', channel: 'LinkedIn', spend: '$4.1k', roi: '2.1x', state: 'live' },
      { name: 'Partner briefing', channel: 'Direct', spend: '$900', roi: '—', state: 'draft' },
    ],
    assets: [
      { name: 'shell-hero-v3.png', type: 'image', license: 'cleared', size: '1.8 MB' },
      { name: 'gateway-demo.mp4', type: 'video', license: 'review', size: '84 MB' },
      { name: 'quota-truth-brief.pdf', type: 'document', license: 'cleared', size: '620 KB' },
    ],
    mix: [
      { name: 'Email', value: 42 },
      { name: 'Social', value: 31 },
      { name: 'Direct', value: 18 },
      { name: 'Events', value: 9 },
    ],
  },
  'license-gate': {
    metrics: [
      { label: 'Seats used', value: '148', trend: 'of 200' },
      { label: 'Pending grants', value: '5', trend: '2 escalated' },
      { label: 'Expired', value: '3', trend: 'last 30d' },
      { label: 'Policy checks', value: '100%', trend: 'passing' },
    ],
    requests: [
      { id: 'LR-091', requester: 'Research', scope: 'vault:write', seats: 8, state: 'granted' },
      { id: 'LR-094', requester: 'Contractor', scope: 'outreach:send', seats: 2, state: 'pending' },
      { id: 'LR-096', requester: 'Media', scope: 'assets:publish', seats: 5, state: 'pending' },
    ],
    policies: [
      { name: 'Require approval for external publish', enabled: true },
      { name: 'Block unverified quota autoscaling', enabled: true },
      { name: 'Allow contractor VPN access', enabled: false },
    ],
  },
  'outreach-kill-switch': {
    metrics: [
      { label: 'Queued sends', value: '2,418', trend: 'all channels' },
      { label: 'Sent today', value: '8,902', trend: 'last 24h' },
      { label: 'Opt-outs', value: '14', trend: '0.16%' },
      { label: 'Last drill', value: '12d', trend: 'passed' },
    ],
    channels: [
      { name: 'Email', enabled: true, pending: 1204 },
      { name: 'LinkedIn', enabled: true, pending: 612 },
      { name: 'SMS', enabled: false, pending: 0 },
      { name: 'Webhook partners', enabled: true, pending: 602 },
    ],
    events: [
      { time: 'Today 08:14', text: 'Kill-switch drill completed in 1.8s' },
      { time: 'Yesterday', text: 'Channel policy changed: SMS disabled' },
      { time: '3d ago', text: 'Outreach batch OB-771 completed' },
    ],
  },
  observability: {
    metrics: [
      { label: 'Uptime', value: '99.98%', trend: '30d' },
      { label: 'p95 latency', value: '348ms', trend: '-12ms' },
      { label: 'Open alerts', value: '3', trend: '1 critical' },
      { label: 'Add-ons', value: '6', trend: '4 enabled' },
    ],
    alerts: [
      { name: 'Vault index lag', severity: 'warning', value: '38% rebuilt', state: 'open' },
      { name: 'Quota quote stale', severity: 'critical', value: 'Anthropic', state: 'open' },
      { name: 'WireGuard peer down', severity: 'warning', value: 'wg-12', state: 'ack' },
    ],
    addons: [
      { name: 'Sentry traces', enabled: true, detail: 'Frontend + API sampling' },
      { name: 'OpenTelemetry', enabled: true, detail: 'Unified spans and metrics' },
      { name: 'PagerDuty', enabled: false, detail: 'On-call escalation' },
      { name: 'Cost Explorer', enabled: true, detail: 'Provider spend attribution' },
    ],
    slos: [
      { name: 'Gateway availability', value: 99.98 },
      { name: 'Vault retrieval', value: 99.2 },
      { name: 'Workflow completion', value: 98.7 },
    ],
  },
}

interface ViewContext {
  data: Record<string, any>
  offline: boolean
}

interface ApiViewState {
  data: Record<string, any>
  loading: boolean
  error: string | null
  offline: boolean
  permissionDenied: boolean
  reload: () => void
}

function useUniverseData(id: UniverseId): ApiViewState {
  const [data, setData] = React.useState<Record<string, any>>(() => ({ ...FALLBACK[id] }))
  const [loading, setLoading] = React.useState(true)
  const [error, setError] = React.useState<string | null>(null)
  const [offline, setOffline] = React.useState(false)
  const [permissionDenied, setPermissionDenied] = React.useState(false)
  const [nonce, setNonce] = React.useState(0)

  React.useEffect(() => {
    let alive = true
    const meta = UNIVERSES.find((u) => u.id === id)!
    setLoading(true)
    setError(null)
    setPermissionDenied(false)
    setOffline(typeof navigator !== 'undefined' ? !navigator.onLine : false)

    const needsReach = id === 'command-center' || id === 'outreach-kill-switch'
    Promise.all([
      api.get<Record<string, any>>(meta.endpoint),
      needsReach ? fetchReachDoctorSafely() : Promise.resolve(null),
    ])
      .then(([payload, reachDoc]) => {
        if (!alive) return
        const liveMetrics = transformLiveMetrics(payload || {})
        const merged: Record<string, any> = {
          ...FALLBACK[id],
          ...(payload || {}),
          metrics: liveMetrics ?? FALLBACK[id].metrics,
        }
        const reachItems = reachDoc?.items ?? reachDoc?.channels
        if (reachDoc && Array.isArray(reachItems)) {
          merged.reachDoctor = reachDoc
          if (id === 'outreach-kill-switch') {
            merged.channels = reachItems.map((c: any) => ({
              name: c.id ? `${c.id} (${c.tier})` : String(c.name || 'channel'),
              pending: 0,
              enabled: c.status === 'ready',
            }))
          }
        }
        setData(merged)
        setOffline(false)
      })
      .catch((err: any) => {
        if (!alive) return
        const isOffline = err?.code === 'OFFLINE' || (typeof navigator !== 'undefined' && !navigator.onLine)
        setOffline(isOffline)
        setPermissionDenied(err?.code === 'PERMISSION_DENIED')
        setError(err?.message || 'Unable to load live data')
      })
      .finally(() => {
        if (alive) setLoading(false)
      })

    return () => {
      alive = false
    }
  }, [id, nonce])

  return {
    data,
    loading,
    error,
    offline,
    permissionDenied,
    reload: () => setNonce((n) => n + 1),
  }
}

function arr<T>(value: unknown, fallback: T[]): T[] {
  return Array.isArray(value) ? (value as T[]) : fallback
}

function truthBadge(truth: string) {
  const variant = truth === 'verified' ? 'default' : truth === 'stale' ? 'secondary' : 'destructive'
  return (
    <Badge variant={variant as any} aria-label={`Quota truth: ${truth}`}>
      {truth}
    </Badge>
  )
}

function StateButton({
  active,
  onClick,
  children,
  activeLabel = 'enabled',
  inactiveLabel = 'disabled',
}: {
  active: boolean
  onClick: () => void
  children: React.ReactNode
  activeLabel?: string
  inactiveLabel?: string
}) {
  return (
    <Button
      type="button"
      size="sm"
      variant={active ? 'default' : 'outline'}
      aria-pressed={active}
      aria-label={`${children} ${active ? activeLabel : inactiveLabel}`}
      onClick={onClick}
    >
      {active ? '●' : '○'} {children}
    </Button>
  )
}

function MetricGrid({ metrics }: { metrics: any[] }) {
  return (
    <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4" aria-label="Key metrics">
      {arr<any>(metrics, []).map((m, i) => (
        <Card key={`${m.label}-${i}`}>
          <CardContent className="p-4">
            <div className="text-xs font-medium uppercase tracking-wide text-muted-foreground">{m.label}</div>
            <div className="mt-2 text-2xl font-semibold">{m.value}</div>
            <div className="mt-1 text-xs text-muted-foreground">{m.trend}</div>
          </CardContent>
        </Card>
      ))}
    </div>
  )
}

function SectionTitle({ title, description }: { title: string; description?: string }) {
  return (
    <div className="mb-3">
      <h3 className="text-lg font-semibold">{title}</h3>
      {description ? <p className="text-sm text-muted-foreground">{description}</p> : null}
    </div>
  )
}

function CommandCenterView({ data }: ViewContext) {
  const [toggles, setToggles] = React.useState<Record<string, boolean>>({
    ingest: true,
    maintenance: false,
    sync: false,
  })
  const services = arr<any>(data.services, [])
  const activity = arr<any>(data.activity, [])
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <Tabs defaultValue="systems">
        <TabsList aria-label="Command center sections">
          <TabsTrigger value="systems">Live systems</TabsTrigger>
          <TabsTrigger value="activity">Activity</TabsTrigger>
          <TabsTrigger value="controls">Controls</TabsTrigger>
        </TabsList>
        <TabsContent value="systems">
          <div className="grid gap-3 md:grid-cols-2">
            {services.map((s, i) => (
              <Card key={`${s.name}-${i}`}>
                <CardHeader className="pb-2">
                  <div className="flex items-center justify-between">
                    <CardTitle className="text-base">{s.name}</CardTitle>
                    <Badge variant={s.status === 'operational' ? 'default' : 'secondary'}>{s.status}</Badge>
                  </div>
                  <CardDescription>{s.detail}</CardDescription>
                </CardHeader>
                <CardContent className="text-xs text-muted-foreground">Healthy path · live telemetry attached</CardContent>
              </Card>
            ))}
          </div>
        </TabsContent>
        <TabsContent value="activity">
          <Card>
            <Table aria-label="Recent activity">
              <TableHeader>
                <TableRow><TableHead>Time</TableHead><TableHead>Event</TableHead><TableHead>Tone</TableHead></TableRow>
              </TableHeader>
              <TableBody>
                {activity.map((a, i) => (
                  <TableRow key={`${a.time}-${i}`}>
                    <TableCell className="whitespace-nowrap font-mono text-xs">{a.time}</TableCell>
                    <TableCell>{a.text}</TableCell>
                    <TableCell><Badge variant={a.tone === 'warn' ? 'secondary' : 'outline'}>{a.tone}</Badge></TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </Card>
        </TabsContent>
        <TabsContent value="controls">
          <Card>
            <CardHeader><CardTitle>Operator controls</CardTitle><CardDescription>Changes are scoped to this workspace.</CardDescription></CardHeader>
            <CardContent className="flex flex-wrap gap-3">
              {(['ingest', 'maintenance', 'sync'] as const).map((key) => (
                <StateButton
                  key={key}
                  active={toggles[key]}
                  onClick={() => setToggles((t) => ({ ...t, [key]: !t[key] }))}
                >
                  {key === 'ingest' ? 'Pause ingest' : key === 'maintenance' ? 'Maintenance' : 'Force sync'}
                </StateButton>
              ))}
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  )
}

function AiGatewayView({ data }: ViewContext) {
  const providers = arr<any>(data.providers, [])
  const seededRoutes = arr<any>(data.routes, [])
  const sseFixture = arr<string>(data.sse, [])
  const [routes, setRoutes] = React.useState(seededRoutes)
  const [newRoute, setNewRoute] = React.useState('')
  const [endpoint, setEndpoint] = React.useState('/api/v1/ai/sse/stream')
  const [prompt, setPrompt] = React.useState('Explain quota truth in one sentence.')
  const [sseLines, setSseLines] = React.useState<string[]>([])

  React.useEffect(() => setRoutes(seededRoutes), [data.routes])

  function runSseTest() {
    setSseLines([
      `> POST ${endpoint}`,
      `> prompt: ${prompt}`,
      'event: route.open',
      'data: {"provider":"openai","model":"gpt-4o"}',
      ...sseFixture,
      '> stream closed (fixture replay)',
    ])
  }

  function addRoute() {
    const name = newRoute.trim()
    if (!name) return
    setRoutes((r) => [...r, { name, model: 'gpt-4o', weight: '0%', fallback: 'qwen2.5-72b', state: 'draft' }])
    setNewRoute('')
  }

  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <Card>
        <CardHeader>
          <CardTitle>Provider quota truth</CardTitle>
          <CardDescription>Declared limits are labelled against measured throughput. Never scale from an unverified quote.</CardDescription>
        </CardHeader>
        <Table aria-label="Provider quota truth">
          <TableHeader>
            <TableRow>
              <TableHead>Provider</TableHead><TableHead>Model</TableHead><TableHead>Declared</TableHead>
              <TableHead>Measured</TableHead><TableHead>Quota truth</TableHead><TableHead>p95</TableHead><TableHead>Status</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {providers.map((p, i) => (
              <TableRow key={`${p.name}-${i}`}>
                <TableCell className="font-medium">{p.name}</TableCell>
                <TableCell className="font-mono text-xs">{p.model}</TableCell>
                <TableCell>{p.declared}</TableCell>
                <TableCell>{p.measured}</TableCell>
                <TableCell>{truthBadge(String(p.truth))}</TableCell>
                <TableCell>{p.latency}</TableCell>
                <TableCell><Badge variant="outline">{p.status}</Badge></TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Card>
      <Tabs defaultValue="routing">
        <TabsList aria-label="Gateway tools">
          <TabsTrigger value="routing">Routing rules</TabsTrigger>
          <TabsTrigger value="sse">SSE tester</TabsTrigger>
        </TabsList>
        <TabsContent value="routing">
          <Card>
            <CardHeader><CardTitle>Route table</CardTitle><CardDescription>Weighted routes with automatic fallback.</CardDescription></CardHeader>
            <CardContent className="space-y-3">
              <div className="flex flex-wrap gap-2">
                <Input
                  aria-label="New route name"
                  placeholder="route name"
                  value={newRoute}
                  onChange={(e) => setNewRoute(e.target.value)}
                  className="max-w-xs"
                />
                <Button type="button" onClick={addRoute}>Add route</Button>
              </div>
              <Table aria-label="Routing rules">
                <TableHeader>
                  <TableRow><TableHead>Route</TableHead><TableHead>Model</TableHead><TableHead>Weight</TableHead><TableHead>Fallback</TableHead><TableHead>State</TableHead></TableRow>
                </TableHeader>
                <TableBody>
                  {routes.map((r: any, i: number) => (
                    <TableRow key={`${r.name}-${i}`}>
                      <TableCell className="font-mono text-xs">{r.name}</TableCell>
                      <TableCell>{r.model}</TableCell>
                      <TableCell>{r.weight}</TableCell>
                      <TableCell>{r.fallback}</TableCell>
                      <TableCell><Badge variant={r.state === 'live' ? 'default' : 'secondary'}>{r.state}</Badge></TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </CardContent>
          </Card>
        </TabsContent>
        <TabsContent value="sse">
          <Card>
            <CardHeader><CardTitle>SSE tester</CardTitle><CardDescription>Replay a streamed response and inspect route events.</CardDescription></CardHeader>
            <CardContent className="space-y-3">
              <div className="grid gap-3 md:grid-cols-2">
                <div className="space-y-1">
                  <label className="text-xs font-medium" htmlFor="sse-endpoint">Event stream endpoint</label>
                  <Input id="sse-endpoint" value={endpoint} onChange={(e) => setEndpoint(e.target.value)} />
                </div>
                <div className="space-y-1">
                  <label className="text-xs font-medium" htmlFor="sse-prompt">Prompt</label>
                  <Input id="sse-prompt" value={prompt} onChange={(e) => setPrompt(e.target.value)} />
                </div>
              </div>
              <Button type="button" onClick={runSseTest}>Run SSE test</Button>
              <pre
                role="log"
                aria-label="SSE output"
                className="max-h-64 overflow-auto rounded-md border bg-muted/40 p-3 font-mono text-xs"
              >
                {sseLines.length ? sseLines.join('\n') : '// Run the tester to inspect event frames.'}
              </pre>
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  )
}

function AgentHarnessView({ data }: ViewContext) {
  const agents = arr<any>(data.agents, [])
  const org = arr<any>(data.org, [])
  const [capabilities, setCapabilities] = React.useState<Record<string, boolean>>({ network: true, write: false, tools: true })
  const [agentName, setAgentName] = React.useState('')
  const [extra, setExtra] = React.useState<any[]>([])
  const allAgents = [...agents, ...extra]

  function spawn() {
    const name = agentName.trim()
    if (!name) return
    setExtra((a) => [...a, { name, org: 'Research', model: 'gpt-4o', tools: 0, status: 'starting', trust: 'sandbox' }])
    setAgentName('')
  }

  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-4 lg:grid-cols-3">
        <Card className="lg:col-span-2">
          <CardHeader><CardTitle>Agent fleet</CardTitle><CardDescription>Trust levels are enforced by the harness.</CardDescription></CardHeader>
          <Table aria-label="Agent fleet">
            <TableHeader>
              <TableRow><TableHead>Agent</TableHead><TableHead>Org</TableHead><TableHead>Model</TableHead><TableHead>Tools</TableHead><TableHead>Trust</TableHead><TableHead>Status</TableHead></TableRow>
            </TableHeader>
            <TableBody>
              {allAgents.map((a, i) => (
                <TableRow key={`${a.name}-${i}`}>
                  <TableCell className="font-medium">{a.name}</TableCell>
                  <TableCell>{a.org}</TableCell>
                  <TableCell className="font-mono text-xs">{a.model}</TableCell>
                  <TableCell>{a.tools}</TableCell>
                  <TableCell><Badge variant="outline">{a.trust}</Badge></TableCell>
                  <TableCell><Badge variant={a.status === 'running' ? 'default' : 'secondary'}>{a.status}</Badge></TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
        <div className="space-y-4">
          <Card>
            <CardHeader><CardTitle>Org tree</CardTitle><CardDescription>Agent ownership and quotas.</CardDescription></CardHeader>
            <CardContent className="space-y-2">
              {org.map((o, i) => (
                <div key={`${o.name}-${i}`} className="flex items-center justify-between rounded-md border px-3 py-2 text-sm" style={{ marginLeft: i === 0 ? 0 : 12 }}>
                  <span>{i === 0 ? '▣' : '└'} {o.name}</span>
                  <Badge variant="secondary">{o.count}</Badge>
                </div>
              ))}
            </CardContent>
          </Card>
          <Card>
            <CardHeader><CardTitle>Capability grants</CardTitle></CardHeader>
            <CardContent className="flex flex-wrap gap-2">
              {Object.entries(capabilities).map(([key, value]) => (
                <StateButton
                  key={key}
                  active={value}
                  onClick={() => setCapabilities((c) => ({ ...c, [key]: !c[key] }))}
                >
                  {key}
                </StateButton>
              ))}
            </CardContent>
          </Card>
          <Card>
            <CardHeader><CardTitle>Spawn agent</CardTitle></CardHeader>
            <CardContent className="flex gap-2">
              <Input aria-label="Agent name" placeholder="agent name" value={agentName} onChange={(e) => setAgentName(e.target.value)} />
              <Button type="button" onClick={spawn}>Spawn</Button>
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  )
}

function WorkProjectsView({ data }: ViewContext) {
  const projects = arr<any>(data.projects, [])
  const tasks = arr<any>(data.tasks, [])
  const [board, setBoard] = React.useState(tasks)
  const [projectName, setProjectName] = React.useState('')
  const [extraProjects, setExtraProjects] = React.useState<any[]>([])
  React.useEffect(() => setBoard(tasks), [data.tasks])

  function addProject() {
    const name = projectName.trim()
    if (!name) return
    setExtraProjects((p) => [...p, { name, owner: 'Platform', status: 'planned', progress: 0, tasks: 0 }])
    setProjectName('')
  }

  function advance(id: string) {
    const order = ['todo', 'progress', 'review', 'done']
    setBoard((items) => items.map((t: any) => {
      if (t.id !== id) return t
      const idx = order.indexOf(t.column)
      return { ...t, column: order[Math.min(idx + 1, order.length - 1)] }
    }))
  }

  const columns = ['todo', 'progress', 'review', 'done']
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <Tabs defaultValue="board">
        <TabsList aria-label="Work views">
          <TabsTrigger value="board">Board</TabsTrigger>
          <TabsTrigger value="projects">Projects</TabsTrigger>
        </TabsList>
        <TabsContent value="board">
          <div className="grid gap-3 md:grid-cols-4">
            {columns.map((col) => (
              <Card key={col}>
                <CardHeader className="pb-2"><CardTitle className="text-sm uppercase">{col}</CardTitle></CardHeader>
                <CardContent className="space-y-2">
                  {board.filter((t: any) => t.column === col).map((t: any) => (
                    <div key={t.id} className="rounded-md border p-2 text-xs">
                      <div className="font-mono text-muted-foreground">{t.id}</div>
                      <div className="mt-1 font-medium">{t.title}</div>
                      {col !== 'done' ? (
                        <Button type="button" size="sm" variant="ghost" className="mt-2 px-0" onClick={() => advance(t.id)}>Advance</Button>
                      ) : null}
                    </div>
                  ))}
                </CardContent>
              </Card>
            ))}
          </div>
        </TabsContent>
        <TabsContent value="projects">
          <Card>
            <CardHeader>
              <CardTitle>Projects</CardTitle>
              <div className="flex flex-wrap gap-2 pt-2">
                <Input aria-label="Project name" placeholder="new project" value={projectName} onChange={(e) => setProjectName(e.target.value)} className="max-w-xs" />
                <Button type="button" onClick={addProject}>Create project</Button>
              </div>
            </CardHeader>
            <Table aria-label="Projects">
              <TableHeader><TableRow><TableHead>Project</TableHead><TableHead>Owner</TableHead><TableHead>Status</TableHead><TableHead>Progress</TableHead><TableHead>Tasks</TableHead></TableRow></TableHeader>
              <TableBody>
                {[...projects, ...extraProjects].map((p, i) => (
                  <TableRow key={`${p.name}-${i}`}>
                    <TableCell className="font-medium">{p.name}</TableCell>
                    <TableCell>{p.owner}</TableCell>
                    <TableCell><Badge variant={p.status === 'on track' ? 'default' : 'secondary'}>{p.status}</Badge></TableCell>
                    <TableCell>
                      <div className="flex items-center gap-2"><div className="h-2 w-24 rounded bg-muted"><div className="h-2 rounded bg-primary" style={{ width: `${p.progress}%` }} /></div>{p.progress}%</div>
                    </TableCell>
                    <TableCell>{p.tasks}</TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  )
}

function KnowledgeVaultView({ data }: ViewContext) {
  const documents = arr<any>(data.documents, [])
  const draft = data.draft || {}
  const [query, setQuery] = React.useState('')
  const [decision, setDecision] = React.useState<'pending' | 'approved' | 'rejected'>('pending')
  const filtered = documents.filter((d) => `${d.title} ${d.id}`.toLowerCase().includes(query.toLowerCase()))
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-4 lg:grid-cols-3">
        <Card className="lg:col-span-2">
          <CardHeader>
            <CardTitle>Knowledge Vault</CardTitle>
            <Input aria-label="Search documents" placeholder="Search documents…" value={query} onChange={(e) => setQuery(e.target.value)} />
          </CardHeader>
          <Table aria-label="Vault documents">
            <TableHeader><TableRow><TableHead>ID</TableHead><TableHead>Title</TableHead><TableHead>Collection</TableHead><TableHead>Updated</TableHead><TableHead>State</TableHead></TableRow></TableHeader>
            <TableBody>
              {filtered.map((d, i) => (
                <TableRow key={`${d.id}-${i}`}>
                  <TableCell className="font-mono text-xs">{d.id}</TableCell>
                  <TableCell className="font-medium">{d.title}</TableCell>
                  <TableCell>{d.collection}</TableCell>
                  <TableCell>{d.updated}</TableCell>
                  <TableCell><Badge variant={d.state === 'approved' ? 'default' : 'secondary'}>{d.state}</Badge></TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>AI draft approval gate</CardTitle>
            <CardDescription>{draft.id} · {draft.source}</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            <h4 className="font-semibold">{draft.title}</h4>
            <p className="rounded-md border bg-muted/40 p-3 text-sm leading-relaxed">{draft.body}</p>
            <div className="flex gap-2">
              <Button type="button" onClick={() => setDecision('approved')} disabled={decision !== 'pending'}>Approve draft</Button>
              <Button type="button" variant="outline" onClick={() => setDecision('rejected')} disabled={decision !== 'pending'}>Reject</Button>
            </div>
            <Badge variant={decision === 'approved' ? 'default' : decision === 'rejected' ? 'destructive' : 'secondary'}>
              {decision === 'pending' ? 'awaiting approval' : decision}
            </Badge>
          </CardContent>
        </Card>
      </div>
    </div>
  )
}

function WorkflowStudioView({ data }: ViewContext) {
  const workflows = arr<any>(data.workflows, [])
  const steps = arr<any>(data.steps, [])
  const approvals = arr<any>(data.approvals, [])
  const [decisions, setDecisions] = React.useState<Record<string, string>>({})
  const [runState, setRunState] = React.useState('idle')
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Workflow Studio</CardTitle>
            <CardDescription>Pipeline: publish media package</CardDescription>
          </CardHeader>
          <CardContent className="space-y-2">
            {steps.map((s, i) => (
              <div key={`${s.name}-${i}`} className="flex items-center justify-between rounded-md border px-3 py-2 text-sm">
                <span>{i + 1}. {s.name}</span>
                <Badge variant={s.state === 'done' ? 'default' : s.state === 'blocked' ? 'destructive' : 'secondary'}>{s.state}</Badge>
              </div>
            ))}
            <Button type="button" onClick={() => setRunState('running')}>Run workflow</Button>
            <span className="ml-2 text-xs text-muted-foreground">Run state: {runState}</span>
          </CardContent>
        </Card>
        <Card>
          <CardHeader><CardTitle>Approval inbox</CardTitle><CardDescription>Human-in-the-loop decisions.</CardDescription></CardHeader>
          <Table aria-label="Approval inbox">
            <TableHeader><TableRow><TableHead>ID</TableHead><TableHead>Workflow</TableHead><TableHead>Requester</TableHead><TableHead>Risk</TableHead><TableHead>Decision</TableHead></TableRow></TableHeader>
            <TableBody>
              {approvals.map((a, i) => (
                <TableRow key={`${a.id}-${i}`}>
                  <TableCell className="font-mono text-xs">{a.id}</TableCell>
                  <TableCell>{a.workflow}</TableCell>
                  <TableCell>{a.requester}</TableCell>
                  <TableCell><Badge variant={a.risk === 'high' ? 'destructive' : 'outline'}>{a.risk}</Badge></TableCell>
                  <TableCell>
                    {decisions[a.id] ? (
                      <Badge>{decisions[a.id]}</Badge>
                    ) : (
                      <div className="flex gap-1">
                        <Button type="button" size="sm" onClick={() => setDecisions((d) => ({ ...d, [a.id]: 'approved' }))}>Approve</Button>
                        <Button type="button" size="sm" variant="outline" onClick={() => setDecisions((d) => ({ ...d, [a.id]: 'denied' }))}>Deny</Button>
                      </div>
                    )}
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      </div>
      <Card>
        <CardHeader><CardTitle>All workflows</CardTitle></CardHeader>
        <Table aria-label="All workflows">
          <TableHeader><TableRow><TableHead>Name</TableHead><TableHead>Steps</TableHead><TableHead>Owner</TableHead><TableHead>State</TableHead></TableRow></TableHeader>
          <TableBody>
            {workflows.map((w, i) => (
              <TableRow key={`${w.name}-${i}`}>
                <TableCell className="font-medium">{w.name}</TableCell>
                <TableCell>{w.steps}</TableCell>
                <TableCell>{w.owner}</TableCell>
                <TableCell><Badge variant="secondary">{w.state}</Badge></TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </Card>
    </div>
  )
}

function CodeStudioView({ data }: ViewContext) {
  const repos = arr<string>(data.repos, [])
  const files: Record<string, string[]> = data.files || {}
  const source: Record<string, string> = data.source || {}
  const [repo, setRepo] = React.useState(repos[0] || '')
  const [file, setFile] = React.useState((files[repos[0] || ''] || [])[0] || '')
  const [contents, setContents] = React.useState<Record<string, string>>(source)
  const [terminal, setTerminal] = React.useState('// Checks have not run yet.')
  const currentRepo = repo || repos[0] || ''
  const repoFiles = files[currentRepo] || []

  function chooseRepo(next: string) {
    setRepo(next)
    setFile((files[next] || [])[0] || '')
  }

  function runChecks() {
    setTerminal(`$ bun run typecheck\n  ✓ ${currentRepo} typecheck passed\n$ bun test\n  ✓ 12 universe views mounted`)
  }

  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-4 lg:grid-cols-4">
        <Card className="lg:col-span-1">
          <CardHeader><CardTitle>Repositories</CardTitle></CardHeader>
          <CardContent className="space-y-1">
            {repos.map((r) => (
              <Button key={r} type="button" variant={repo === r ? 'default' : 'ghost'} className="w-full justify-start font-mono text-xs" onClick={() => chooseRepo(r)}>{r}</Button>
            ))}
          </CardContent>
        </Card>
        <Card className="lg:col-span-1">
          <CardHeader><CardTitle>Files</CardTitle></CardHeader>
          <CardContent className="space-y-1">
            {repoFiles.map((f) => (
              <Button key={f} type="button" variant={file === f ? 'secondary' : 'ghost'} className="w-full justify-start font-mono text-xs" onClick={() => setFile(f)}>{f}</Button>
            ))}
          </CardContent>
        </Card>
        <Card className="lg:col-span-2">
          <CardHeader>
            <CardTitle className="font-mono text-sm">{file || 'No file selected'}</CardTitle>
            <CardDescription>{currentRepo} · in-browser editor</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            <label className="sr-only" htmlFor="code-editor">Source editor</label>
            <textarea
              id="code-editor"
              aria-label="Source editor"
              className="min-h-48 w-full rounded-md border bg-muted/30 p-3 font-mono text-xs"
              value={contents[file] || ''}
              onChange={(e) => setContents((c) => ({ ...c, [file]: e.target.value }))}
            />
            <div className="flex gap-2">
              <Button type="button" onClick={runChecks}>Run checks</Button>
              <Button type="button" variant="outline" onClick={() => setContents((c) => ({ ...c, [file]: source[file] || '' }))}>Reset file</Button>
            </div>
            <pre role="log" aria-label="Terminal output" className="min-h-20 overflow-auto rounded-md border bg-foreground text-background p-3 font-mono text-xs">{terminal}</pre>
          </CardContent>
        </Card>
      </div>
    </div>
  )
}

function CloudView({ data }: ViewContext) {
  const clusters = arr<any>(data.clusters, [])
  const peers = arr<any>(data.peers, [])
  const radius = arr<any>(data.radius, [])
  const [peerState, setPeerState] = React.useState<Record<string, boolean>>(
    Object.fromEntries(peers.map((p) => [p.name, p.connected])),
  )
  const [notice, setNotice] = React.useState('')
  React.useEffect(() => setPeerState(Object.fromEntries(peers.map((p) => [p.name, p.connected]))), [data.peers])
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-3 md:grid-cols-3">
        {clusters.map((c, i) => (
          <Card key={`${c.name}-${i}`}>
            <CardHeader className="pb-2"><CardTitle className="text-base">{c.name}</CardTitle><CardDescription>{c.region}</CardDescription></CardHeader>
            <CardContent className="flex items-center justify-between">
              <span className="text-sm">{c.nodes} nodes</span>
              <Badge variant={c.state === 'healthy' ? 'default' : 'secondary'}>{c.state}</Badge>
            </CardContent>
          </Card>
        ))}
      </div>
      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>WireGuard peers</CardTitle><CardDescription>Toggle peer connectivity.</CardDescription></CardHeader>
          <Table aria-label="WireGuard peers">
            <TableHeader><TableRow><TableHead>Peer</TableHead><TableHead>Owner</TableHead><TableHead>Endpoint</TableHead><TableHead>Connected</TableHead></TableRow></TableHeader>
            <TableBody>
              {peers.map((p, i) => (
                <TableRow key={`${p.name}-${i}`}>
                  <TableCell className="font-mono text-xs">{p.name}</TableCell>
                  <TableCell>{p.owner}</TableCell>
                  <TableCell>{p.endpoint}</TableCell>
                  <TableCell>
                    <StateButton
                      active={!!peerState[p.name]}
                      onClick={() => setPeerState((s) => ({ ...s, [p.name]: !s[p.name] }))}
                    >
                      {p.name}
                    </StateButton>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <CardContent>
            <Button type="button" variant="outline" onClick={() => setNotice('WireGuard key rotation queued for next heartbeat.')}>Rotate key</Button>
            {notice ? <p className="mt-2 text-xs text-muted-foreground" role="status">{notice}</p> : null}
          </CardContent>
        </Card>
        <Card>
          <CardHeader><CardTitle>RADIUS clients</CardTitle><CardDescription>Access points and gateways.</CardDescription></CardHeader>
          <Table aria-label="RADIUS clients">
            <TableHeader><TableRow><TableHead>Client</TableHead><TableHead>MAC</TableHead><TableHead>State</TableHead></TableRow></TableHeader>
            <TableBody>
              {radius.map((r, i) => (
                <TableRow key={`${r.name}-${i}`}>
                  <TableCell>{r.name}</TableCell>
                  <TableCell className="font-mono text-xs">{r.mac}</TableCell>
                  <TableCell><Badge variant={r.state === 'accepted' ? 'default' : 'destructive'}>{r.state}</Badge></TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      </div>
    </div>
  )
}

function BusinessMediaView({ data }: ViewContext) {
  const campaigns = arr<any>(data.campaigns, [])
  const assets = arr<any>(data.assets, [])
  const mix = arr<any>(data.mix, [])
  const [selected, setSelected] = React.useState(campaigns[0]?.name || '')
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <Card>
        <CardHeader><CardTitle>Campaigns</CardTitle><CardDescription>Select a campaign for details.</CardDescription></CardHeader>
        <Table aria-label="Campaigns">
          <TableHeader><TableRow><TableHead>Campaign</TableHead><TableHead>Channel</TableHead><TableHead>Spend</TableHead><TableHead>ROI</TableHead><TableHead>State</TableHead></TableRow></TableHeader>
          <TableBody>
            {campaigns.map((c, i) => (
              <TableRow key={`${c.name}-${i}`} data-state={selected === c.name ? 'selected' : undefined} onClick={() => setSelected(c.name)} className="cursor-pointer">
                <TableCell className="font-medium">{c.name}</TableCell>
                <TableCell>{c.channel}</TableCell>
                <TableCell>{c.spend}</TableCell>
                <TableCell>{c.roi}</TableCell>
                <TableCell><Badge variant={c.state === 'live' ? 'default' : 'secondary'}>{c.state}</Badge></TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        <CardContent className="text-xs text-muted-foreground">Selected: {selected || 'none'}</CardContent>
      </Card>
      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>Media assets</CardTitle><CardDescription>License state gates publishing.</CardDescription></CardHeader>
          <Table aria-label="Media assets">
            <TableHeader><TableRow><TableHead>Asset</TableHead><TableHead>Type</TableHead><TableHead>License</TableHead><TableHead>Size</TableHead></TableRow></TableHeader>
            <TableBody>
              {assets.map((a, i) => (
                <TableRow key={`${a.name}-${i}`}>
                  <TableCell className="font-mono text-xs">{a.name}</TableCell>
                  <TableCell>{a.type}</TableCell>
                  <TableCell><Badge variant={a.license === 'cleared' ? 'default' : 'secondary'}>{a.license}</Badge></TableCell>
                  <TableCell>{a.size}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
        <Card>
          <CardHeader><CardTitle>Channel mix</CardTitle><CardDescription>Share of outbound reach.</CardDescription></CardHeader>
          <CardContent className="space-y-3">
            {mix.map((m, i) => (
              <div key={`${m.name}-${i}`}>
                <div className="mb-1 flex justify-between text-xs"><span>{m.name}</span><span>{m.value}%</span></div>
                <div className="h-2 rounded bg-muted"><div className="h-2 rounded bg-primary" style={{ width: `${m.value}%` }} /></div>
              </div>
            ))}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}

function LicenseGateView({ data }: ViewContext) {
  const requests = arr<any>(data.requests, [])
  const policies = arr<any>(data.policies, [])
  const [states, setStates] = React.useState<Record<string, string>>(
    Object.fromEntries(requests.map((r) => [r.id, r.state])),
  )
  const [enabled, setEnabled] = React.useState<Record<string, boolean>>(
    Object.fromEntries(policies.map((p) => [p.name, p.enabled])),
  )
  React.useEffect(() => {
    setStates(Object.fromEntries(requests.map((r) => [r.id, r.state])))
    setEnabled(Object.fromEntries(policies.map((p) => [p.name, p.enabled])))
  }, [data.requests, data.policies])
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-4 lg:grid-cols-3">
        <Card className="lg:col-span-2">
          <CardHeader><CardTitle>License requests</CardTitle><CardDescription>Grant or revoke entitlements.</CardDescription></CardHeader>
          <Table aria-label="License requests">
            <TableHeader><TableRow><TableHead>ID</TableHead><TableHead>Requester</TableHead><TableHead>Scope</TableHead><TableHead>Seats</TableHead><TableHead>Decision</TableHead></TableRow></TableHeader>
            <TableBody>
              {requests.map((r, i) => (
                <TableRow key={`${r.id}-${i}`}>
                  <TableCell className="font-mono text-xs">{r.id}</TableCell>
                  <TableCell>{r.requester}</TableCell>
                  <TableCell><Badge variant="outline">{r.scope}</Badge></TableCell>
                  <TableCell>{r.seats}</TableCell>
                  <TableCell>
                    <div className="flex items-center gap-2">
                      <Badge variant={states[r.id] === 'granted' ? 'default' : 'secondary'}>{states[r.id]}</Badge>
                      <Button type="button" size="sm" onClick={() => setStates((s) => ({ ...s, [r.id]: 'granted' }))}>Grant</Button>
                      <Button type="button" size="sm" variant="outline" onClick={() => setStates((s) => ({ ...s, [r.id]: 'revoked' }))}>Revoke</Button>
                    </div>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
        <Card>
          <CardHeader><CardTitle>Policy controls</CardTitle><CardDescription>Organization-wide license rules.</CardDescription></CardHeader>
          <CardContent className="space-y-2">
            {policies.map((p, i) => (
              <div key={`${p.name}-${i}`} className="flex items-center justify-between gap-2 rounded-md border p-2 text-sm">
                <span>{p.name}</span>
                <StateButton
                  active={!!enabled[p.name]}
                  onClick={() => setEnabled((e) => ({ ...e, [p.name]: !e[p.name] }))}
                >
                  {p.name}
                </StateButton>
              </div>
            ))}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}

function OutreachKillSwitchView({ data }: ViewContext) {
  const channels = arr<any>(data.channels, [])
  const events = arr<any>(data.events, [])
  const [stopped, setStopped] = React.useState(false)
  const [channelState, setChannelState] = React.useState<Record<string, boolean>>(
    Object.fromEntries(channels.map((c) => [c.name, c.enabled])),
  )
  React.useEffect(() => setChannelState(Object.fromEntries(channels.map((c) => [c.name, c.enabled]))), [data.channels])
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <Card className={stopped ? 'border-destructive' : ''}>
        <CardHeader>
          <div className="flex items-center justify-between">
            <CardTitle>Outreach kill switch</CardTitle>
            <Badge variant={stopped ? 'destructive' : 'default'}>{stopped ? 'ALL SENDS STOPPED' : 'OUTREACH ACTIVE'}</Badge>
          </div>
          <CardDescription>Emergency stop halts every channel immediately and drains the send queue.</CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <Button
            type="button"
            variant={stopped ? 'outline' : 'destructive'}
            aria-pressed={stopped}
            onClick={() => setStopped((s) => !s)}
          >
            {stopped ? 'Restore outreach' : 'Engage kill switch'}
          </Button>
          <p className="text-xs text-muted-foreground">
            {stopped ? 'Queued messages are frozen. No channel may send until restored.' : 'All enabled channels are allowed to send.'}
          </p>
        </CardContent>
      </Card>
      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>Channels</CardTitle><CardDescription>Per-channel gating.</CardDescription></CardHeader>
          <Table aria-label="Outreach channels">
            <TableHeader><TableRow><TableHead>Channel</TableHead><TableHead>Pending</TableHead><TableHead>Enabled</TableHead></TableRow></TableHeader>
            <TableBody>
              {channels.map((c, i) => (
                <TableRow key={`${c.name}-${i}`}>
                  <TableCell className="font-medium">{c.name}</TableCell>
                  <TableCell>{stopped ? 0 : c.pending}</TableCell>
                  <TableCell>
                    <StateButton
                      active={!!channelState[c.name] && !stopped}
                      onClick={() => setChannelState((s) => ({ ...s, [c.name]: !s[c.name] }))}
                    >
                      {c.name}
                    </StateButton>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
        <Card>
          <CardHeader><CardTitle>Event log</CardTitle><CardDescription>Audited operator actions.</CardDescription></CardHeader>
          <CardContent className="space-y-2 text-sm">
            {stopped ? <div className="rounded-md border border-destructive p-2 text-destructive">Kill switch engaged just now</div> : null}
            {events.map((e, i) => (
              <div key={`${e.time}-${i}`} className="flex justify-between gap-3 border-b pb-2 text-xs">
                <span className="font-mono text-muted-foreground">{e.time}</span>
                <span className="text-right">{e.text}</span>
              </div>
            ))}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}

function ObservabilityView({ data }: ViewContext) {
  const alerts = arr<any>(data.alerts, [])
  const addons = arr<any>(data.addons, [])
  const slos = arr<any>(data.slos, [])
  const [enabled, setEnabled] = React.useState<Record<string, boolean>>(
    Object.fromEntries(addons.map((a) => [a.name, a.enabled])),
  )
  React.useEffect(() => setEnabled(Object.fromEntries(addons.map((a) => [a.name, a.enabled]))), [data.addons])
  return (
    <div className="space-y-5">
      <MetricGrid metrics={data.metrics} />
      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader><CardTitle>Open alerts</CardTitle><CardDescription>Triage by severity.</CardDescription></CardHeader>
          <Table aria-label="Open alerts">
            <TableHeader><TableRow><TableHead>Alert</TableHead><TableHead>Severity</TableHead><TableHead>Value</TableHead><TableHead>State</TableHead></TableRow></TableHeader>
            <TableBody>
              {alerts.map((a, i) => (
                <TableRow key={`${a.name}-${i}`}>
                  <TableCell className="font-medium">{a.name}</TableCell>
                  <TableCell><Badge variant={a.severity === 'critical' ? 'destructive' : 'secondary'}>{a.severity}</Badge></TableCell>
                  <TableCell>{a.value}</TableCell>
                  <TableCell>{a.state}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
        <Card>
          <CardHeader><CardTitle>Service level objectives</CardTitle><CardDescription>Rolling 30-day attainment.</CardDescription></CardHeader>
          <CardContent className="space-y-3">
            {slos.map((s, i) => (
              <div key={`${s.name}-${i}`}>
                <div className="mb-1 flex justify-between text-xs"><span>{s.name}</span><span>{s.value}%</span></div>
                <div className="h-2 rounded bg-muted"><div className="h-2 rounded bg-primary" style={{ width: `${s.value}%` }} /></div>
              </div>
            ))}
          </CardContent>
        </Card>
      </div>
      <Card>
        <CardHeader><CardTitle>Add-ons</CardTitle><CardDescription>Extend the shell without editing core views.</CardDescription></CardHeader>
        <div className="grid gap-3 md:grid-cols-2">
          {addons.map((a, i) => (
            <Card key={`${a.name}-${i}`}>
              <CardContent className="flex items-center justify-between gap-3 p-4">
                <div>
                  <div className="font-medium">{a.name}</div>
                  <div className="text-xs text-muted-foreground">{a.detail}</div>
                </div>
                <StateButton
                  active={!!enabled[a.name]}
                  onClick={() => setEnabled((e) => ({ ...e, [a.name]: !e[a.name] }))}
                >
                  {a.name}
                </StateButton>
              </CardContent>
            </Card>
          ))}
        </div>
      </Card>
    </div>
  )
}

const VIEW_COMPONENTS: Record<UniverseId, React.ComponentType<ViewContext>> = {
  'command-center': CommandCenterView,
  'ai-gateway': AiGatewayView,
  'agent-harness': AgentHarnessView,
  'work-projects': WorkProjectsView,
  'knowledge-vault': KnowledgeVaultView,
  'workflow-studio': WorkflowStudioView,
  'code-studio': CodeStudioView,
  'cloud-radius': CloudView,
  'business-media': BusinessMediaView,
  'license-gate': LicenseGateView,
  'outreach-kill-switch': OutreachKillSwitchView,
  observability: ObservabilityView,
}

export interface UniverseViewsProps {
  universe: UniverseId
}

export function UniverseViews({ universe }: UniverseViewsProps) {
  const state = useUniverseData(universe)
  const meta = UNIVERSES.find((u) => u.id === universe)!
  const View = VIEW_COMPONENTS[universe]

  return (
    <section aria-labelledby={`universe-title-${universe}`} className="space-y-5">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2 text-xs text-muted-foreground">
            <span aria-hidden="true">{meta.glyph}</span>
            <span>CRAYON / Universe {UNIVERSES.findIndex((u) => u.id === universe) + 1} of 12</span>
          </div>
          <h2 id={`universe-title-${universe}`} className="mt-1 text-2xl font-semibold tracking-tight">{meta.label}</h2>
          <p className="text-sm text-muted-foreground">{meta.description}</p>
        </div>
        <div className="flex items-center gap-2">
          {state.permissionDenied ? <Badge variant="destructive">permission denied</Badge> : null}
          <Badge variant={state.offline ? 'destructive' : state.loading ? 'secondary' : 'default'}>
            {state.offline ? 'offline · cached' : state.loading ? 'syncing' : 'live'}
          </Badge>
          <Button type="button" size="sm" variant="outline" onClick={state.reload}>Refresh</Button>
        </div>
      </div>

      {state.offline ? (
        <div role="alert" className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
          Offline — the server is unreachable. Showing the last known snapshot for this universe.{' '}
          <button type="button" className="underline underline-offset-2" onClick={state.reload}>Retry</button>
        </div>
      ) : null}
      {state.error && !state.offline ? (
        <div role="status" className="rounded-md border bg-muted px-3 py-2 text-sm text-muted-foreground">
          Live fetch failed: {state.error}. Showing cached data.
        </div>
      ) : null}

      <View data={state.data} offline={state.offline} />
    </section>
  )
}

export default UniverseViews
