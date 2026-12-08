export interface ApiState<T> {
  data: T | null;
  loading: boolean;
  error: string | null;
  offline: boolean;
  permissionDenied: boolean;
  empty: boolean;
}

export interface ApiClientOptions extends RequestInit {
  params?: Record<string, string | number | boolean | undefined>;
  timeoutMs?: number;
  signal?: AbortSignal;
}

export interface HealthCheck {
  status: 'ok' | 'degraded' | 'down';
  timestamp: string;
  services?: Record<string, 'ok' | 'degraded' | 'down'>;
}

export interface ReadyCheck {
  ready: boolean;
  timestamp: string;
  checks: Record<string, boolean>;
}

export interface UniverseSummary {
  id: string;
  label: string;
  short: string;
  glyph: string;
  description: string;
  endpoint: string;
}

export interface UniversesResponse {
  universes: UniverseSummary[];
}

export interface NormalizeRequest {
  text: string;
  context?: Record<string, unknown>;
}

export interface NormalizeResponse {
  normalized: string;
  tokens: number;
  provider?: string;
  model?: string;
  confidence?: number;
}

export interface ReachDoctorResponse {
  ok?: boolean;
  ready?: boolean;
  ready_count?: number;
  total_channels?: number;
  items?: Array<{
    id: string;
    tier: string;
    backend: string;
    status: string;
    missing_binaries: string[];
    read_only_enforced: boolean;
  }>;
  channels?: Array<{
    name: string;
    status: 'ready' | 'degraded' | 'down';
    detail?: string;
  }>;
  meta?: Record<string, unknown>;
  timestamp?: string;
}

export interface ReachChannelsResponse {
  channels: Array<{
    name: string;
    enabled: boolean;
    pending: number;
    status: 'ready' | 'degraded' | 'down';
  }>;
}

export interface AuditLogResponse {
  entries: Array<{
    id: string;
    timestamp: string;
    action: string;
    actor: string;
    target: string;
    result: 'success' | 'failure' | 'pending';
    metadata?: Record<string, unknown>;
  }>;
  cursor?: string;
}

export interface CloudStatusResponse {
  clusters: Array<{
    name: string;
    region: string;
    nodes: number;
    state: 'healthy' | 'degraded' | 'maintenance';
  }>;
  wireguard: {
    peers_total: number;
    peers_connected: number;
  };
  radius: {
    clients_total: number;
    clients_accepted: number;
  };
}

export interface BusinessLedgerResponse {
  mrr: number;
  pipeline: number;
  campaigns_live: number;
  assets_pending: number;
  channel_mix: Record<string, number>;
}

export interface OutreachCheckRequest {
  recipient: string;
}

export interface OutreachCheckResponse {
  allowed: boolean;
  reason?: string;
  opt_out?: boolean;
  channel_status?: Record<string, 'ready' | 'blocked'>;
}

export interface KnowledgeSearchRequest {
  query: string;
  limit?: number;
}

export interface KnowledgeSearchResponse {
  results: Array<{
    id: string;
    title: string;
    collection: string;
    snippet: string;
    score: number;
    updated: string;
  }>;
  total: number;
}

export class ApiError extends Error {
  status: number;
  code?: string;

  constructor(status: number, message: string, code?: string) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
  }
}

async function request<T>(endpoint: string, options: ApiClientOptions = {}): Promise<T> {
  const { params, timeoutMs = 8000, signal: externalSignal, ...init } = options;
  let url = endpoint.startsWith('/') ? endpoint : `/api/v1/${endpoint}`;

  if (params) {
    const searchParams = new URLSearchParams();
    Object.entries(params).forEach(([key, val]) => {
      if (val !== undefined) {
        searchParams.append(key, String(val));
      }
    });
    const qs = searchParams.toString();
    if (qs) {
      url += `?${qs}`;
    }
  }

  if (!navigator.onLine) {
    throw new ApiError(0, 'Network connection offline', 'OFFLINE');
  }

  const controller = new AbortController();
  const timeoutId = setTimeout(() => controller.abort(), timeoutMs);

  const signal = externalSignal
    ? AbortSignal.any([controller.signal, externalSignal])
    : controller.signal;

  try {
    const res = await fetch(url, {
      ...init,
      signal,
      headers: {
        'Content-Type': 'application/json',
        ...(init.headers || {}),
      },
    });

    clearTimeout(timeoutId);

    if (res.status === 401 || res.status === 403) {
      throw new ApiError(res.status, 'Permission denied / Unauthorized', 'PERMISSION_DENIED');
    }

    if (!res.ok) {
      let errorMsg = `HTTP Error ${res.status}`;
      try {
        const errorJson = await res.json();
        errorMsg = errorJson.message || errorJson.error || errorMsg;
      } catch {}
      throw new ApiError(res.status, errorMsg);
    }

    if (res.status === 204) {
      return null as T;
    }

    const data = await res.json();
    return data as T;
  } catch (err: any) {
    clearTimeout(timeoutId);
    if (!navigator.onLine || err.code === 'OFFLINE' || err.name === 'TypeError' || err.name === 'AbortError') {
      throw new ApiError(0, 'Device is offline or server unreachable', 'OFFLINE');
    }
    throw err;
  }
}

export const api = {
  get: <T>(url: string, options?: ApiClientOptions) => request<T>(url, { ...options, method: 'GET' }),
  post: <T>(url: string, body?: any, options?: ApiClientOptions) => request<T>(url, { ...options, method: 'POST', body: JSON.stringify(body) }),
  put: <T>(url: string, body?: any, options?: ApiClientOptions) => request<T>(url, { ...options, method: 'PUT', body: JSON.stringify(body) }),
  delete: <T>(url: string, options?: ApiClientOptions) => request<T>(url, { ...options, method: 'DELETE' }),

  // Health & readiness endpoints
  health: (options?: ApiClientOptions) => request<HealthCheck>('/healthz', { ...options, method: 'GET' }),
  ready: (options?: ApiClientOptions) => request<ReadyCheck>('/readyz', { ...options, method: 'GET' }),

  // Universes catalog - supports flat UniverseSummary[] response
  universes: (options?: ApiClientOptions) => request<UniversesResponse>('/api/v1/universes', { ...options, method: 'GET' }),

  // AI chat normalization - fixed endpoint
  normalizeChat: (payload: NormalizeRequest, options?: ApiClientOptions) =>
    request<NormalizeResponse>('/api/v1/ai/normalize', { ...options, method: 'POST', body: JSON.stringify(payload) }),

  // Reach doctor - channel readiness diagnostics
  reachDoctor: (options?: ApiClientOptions) => request<ReachDoctorResponse>('/api/v1/reach/doctor', { ...options, method: 'GET' }),

  // Reach channels - detailed channel status
  reachChannels: (options?: ApiClientOptions) => request<ReachChannelsResponse>('/api/v1/reach/channels', { ...options, method: 'GET' }),

  // Audit log - operator action history
  auditLog: (cursor?: string, options?: ApiClientOptions) =>
    request<AuditLogResponse>('/api/v1/audit/log', { ...options, method: 'GET', params: { cursor } }),

  // Cloud status - clusters, wireguard, radius
  cloudStatus: (options?: ApiClientOptions) => request<CloudStatusResponse>('/api/v1/cloud/status', { ...options, method: 'GET' }),

  // Business ledger - revenue metrics
  businessLedger: (options?: ApiClientOptions) => request<BusinessLedgerResponse>('/api/v1/business/ledger', { ...options, method: 'GET' }),

  // Outreach check - verify if a recipient can receive outreach
  outreachCheck: (recipient: string, headers?: Record<string, string>, options?: ApiClientOptions) =>
    request<OutreachCheckResponse>('/api/v1/outreach/check', {
      ...options,
      method: 'POST',
      body: JSON.stringify({ recipient }),
      headers: { ...headers },
    }),

  // Knowledge search - vault retrieval
  knowledgeSearch: (query: string, limit: number = 10, headers?: Record<string, string>, options?: ApiClientOptions) =>
    request<KnowledgeSearchResponse>('/api/v1/knowledge/search', {
      ...options,
      method: 'POST',
      body: JSON.stringify({ query, limit }),
      headers: { ...headers },
    }),
};

// Typed offline fallback builders
export const offlineFallback = {
  health: (): HealthCheck => ({
    status: 'down',
    timestamp: new Date().toISOString(),
    services: {},
  }),
  ready: (): ReadyCheck => ({
    ready: false,
    timestamp: new Date().toISOString(),
    checks: {},
  }),
  universes: (): UniversesResponse => ({
    universes: [],
  }),
  normalizeChat: (): NormalizeResponse => ({
    normalized: '',
    tokens: 0,
  }),
  reachDoctor: (): ReachDoctorResponse => ({
    ready: false,
    ready_count: 0,
    total_channels: 0,
    channels: [],
    timestamp: new Date().toISOString(),
  }),
  reachChannels: (): ReachChannelsResponse => ({
    channels: [],
  }),
  auditLog: (): AuditLogResponse => ({
    entries: [],
  }),
  cloudStatus: (): CloudStatusResponse => ({
    clusters: [],
    wireguard: { peers_total: 0, peers_connected: 0 },
    radius: { clients_total: 0, clients_accepted: 0 },
  }),
  businessLedger: (): BusinessLedgerResponse => ({
    mrr: 0,
    pipeline: 0,
    campaigns_live: 0,
    assets_pending: 0,
    channel_mix: {},
  }),
  outreachCheck: (): OutreachCheckResponse => ({
    allowed: false,
    reason: 'offline',
  }),
  knowledgeSearch: (): KnowledgeSearchResponse => ({
    results: [],
    total: 0,
  }),
};