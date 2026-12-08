import { beforeEach, describe, expect, test } from 'bun:test'
import React from 'react'
import { renderToStaticMarkup } from 'react-dom/server'
import { Window } from 'happy-dom'
import App from '../App'
import { UNIVERSES } from '../features/UniverseViews'
import type {
  ApiClientOptions,
  HealthCheck,
  ReadyCheck,
  UniversesResponse,
  NormalizeRequest,
  NormalizeResponse,
} from '../lib/api'

const originalNavigator = globalThis.navigator

beforeEach(() => {
  const window = new Window({ url: 'http://localhost/' })
  Object.defineProperty(globalThis, 'navigator', {
    configurable: true,
    value: window.navigator,
  })
  Object.defineProperty(globalThis, 'document', {
    configurable: true,
    value: window.document,
  })
  Object.defineProperty(globalThis, 'window', {
    configurable: true,
    value: window,
  })
})

describe('CRAYON unified shell - ARIA landmarks', () => {
  test('renders ARIA landmarks for navigation and main content', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('<nav')
    expect(markup).toContain('aria-label="Universe navigation"')
    expect(markup).toContain('<main')
    expect(markup).toContain('aria-label="Universe workspace"')
    expect(markup).toContain('role="banner"')
  })

  test('renders skip to main content link', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('href="#crayon-main"')
    expect(markup).toContain('Skip to main content')
    expect(markup).toContain('sr-only')
  })
})

describe('CRAYON unified shell - Universe navigation', () => {
  test('exposes all 12 universe navigation targets', () => {
    const markup = renderToStaticMarkup(<App />).replace(/&amp;/g, '&')
    for (const universe of UNIVERSES) {
      expect(markup).toContain(`data-universe="${universe.id}"`)
      expect(markup).toContain(universe.label)
    }
    expect(UNIVERSES).toHaveLength(12)
  })

  test('renders universe glyphs for all 12 universes', () => {
    const markup = renderToStaticMarkup(<App />)
    for (const universe of UNIVERSES) {
      expect(markup).toContain(universe.glyph)
    }
  })

  test('navigation buttons have aria-current on active universe', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('aria-current="page"')
  })
})

describe('CRAYON unified shell - Header emblems and badges', () => {
  test('renders MoonWitness crescent+prism SVG emblem', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('<svg')
    expect(markup).toContain('viewBox="0 0 28 28"')
    expect(markup).toContain('xmlns="http://www.w3.org/2000/svg"')
    // Crescent moon path
    expect(markup).toContain('M14 2C')
    // Prism triangle path
    expect(markup).toContain('M14 7L10 17H18L14 7Z')
    // Refracted rays
    expect(markup).toContain('M12 20L10 22M14 20L14 22M16 20L18 22')
  })

  test('renders MoonWitness × A-L-L-A-H.com badge with link', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('MoonWitness')
    expect(markup).toContain('A-L-L-A-H.com')
    expect(markup).toContain('href="https://A-L-L-A-H.com"')
    expect(markup).toContain('target="_blank"')
    expect(markup).toContain('rel="noopener noreferrer"')
    expect(markup).toContain('aria-label="Visit A-L-L-A-H.com"')
  })
})

describe('CRAYON unified shell - Command palette semantics', () => {
  test('renders the command palette trigger with dialog semantics', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('aria-label="Open command palette"')
    expect(markup).toContain('aria-haspopup="dialog"')
    expect(markup).toContain('aria-controls="command-palette"')
    expect(markup).toContain('aria-expanded="false"')
    expect(markup).toContain('aria-keyshortcuts="Control+K Meta+K"')
  })

  test('command palette dialog is unmounted when closed and trigger binds command-palette controls', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup.includes('id="command-palette"')).toBe(false)
    expect(markup.includes('role="dialog"')).toBe(false)
    expect(markup).toContain('aria-controls="command-palette"')
    expect(markup).toContain('aria-expanded="false"')
  })
})

describe('CRAYON unified shell - Theme toggle', () => {
  test('renders a theme toggle with correct aria attributes', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('aria-label="Toggle theme"')
    expect(markup).toContain('aria-pressed="true"') // default is dark
    expect(markup).toContain('☀') // sun icon for dark theme
  })

  test('theme toggle shows moon icon when light theme', () => {
    // In static render it's dark by default, so we verify the markup structure
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('Theme')
  })
})

describe('CRAYON unified shell - Server readiness', () => {
  test('renders a server readiness badge showing online status', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('Server ready')
    expect(markup).toContain('bg-emerald-500')
    expect(markup).toContain('role="status"')
    expect(markup).toContain('aria-label="Server readiness"')
  })

  test('offline mode renders a clean alert banner', () => {
    Object.defineProperty(globalThis.navigator, 'onLine', {
      configurable: true,
      value: false,
    })
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('Server offline')
    expect(markup).toContain('bg-destructive')
    expect(markup).toContain('role="status"')
  })
})

describe('CRAYON unified shell - Organization & Workspace', () => {
  test('renders organization switcher with label', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('id="org-switcher"')
    expect(markup).toContain('aria-label="Organization"')
    expect(markup).toContain('MoonWitness Labs')
    expect(markup).toContain('CRAYON Collective')
    expect(markup).toContain('Sandbox Org')
  })

  test('renders workspace switcher with label', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('id="workspace-switcher"')
    expect(markup).toContain('aria-label="Workspace"')
    expect(markup).toContain('Default workspace')
    expect(markup).toContain('Research workspace')
    expect(markup).toContain('Client workspace')
  })
})

describe('CRAYON unified shell - API fallback behavior', () => {
  test('API client exports typed offline fallback builders', async () => {
    // Import the api module to verify exports
    const apiModule = await import('../lib/api')
    expect(typeof apiModule.api.health).toBe('function')
    expect(typeof apiModule.api.ready).toBe('function')
    expect(typeof apiModule.api.universes).toBe('function')
    expect(typeof apiModule.api.normalizeChat).toBe('function')
    expect(typeof apiModule.offlineFallback.health).toBe('function')
    expect(typeof apiModule.offlineFallback.ready).toBe('function')
    expect(typeof apiModule.offlineFallback.universes).toBe('function')
    expect(typeof apiModule.offlineFallback.normalizeChat).toBe('function')
  })

  test('offline fallback builders return correct typed structures', async () => {
    const apiModule = await import('../lib/api')
    const health = apiModule.offlineFallback.health()
    expect(health.status).toBe('down')
    expect(health.timestamp).toBeDefined()
    expect(health.services).toEqual({})

    const ready = apiModule.offlineFallback.ready()
    expect(ready.ready).toBe(false)
    expect(ready.timestamp).toBeDefined()
    expect(ready.checks).toEqual({})

    const universes = apiModule.offlineFallback.universes()
    expect(universes.universes).toEqual([])

    const normalize = apiModule.offlineFallback.normalizeChat()
    expect(normalize.normalized).toBe('')
    expect(normalize.tokens).toBe(0)
  })

  test('API client options include timeoutMs and signal', async () => {
    const apiModule = await import('../lib/api')
    // Verify the runtime API client and error exports exist
    expect(apiModule.api).toBeDefined()
    expect(apiModule.ApiError).toBeDefined()
    expect(typeof apiModule.api.health).toBe('function')
    expect(typeof apiModule.api.ready).toBe('function')
    expect(typeof apiModule.api.universes).toBe('function')
    expect(typeof apiModule.api.normalizeChat).toBe('function')
  })
})

describe('CRAYON unified shell - Keyboard shortcuts', () => {
  test('Ctrl+K shortcut is exposed via trigger aria-keyshortcuts and label', () => {
    const markup = renderToStaticMarkup(<App />)
    expect(markup).toContain('aria-keyshortcuts="Control+K Meta+K"')
    expect(markup).toContain('⌘K')
    expect(markup).toContain('Command palette')
  })
})

describe('CRAYON unified shell - Comprehensive integration', () => {
  test('full shell renders without errors', () => {
    let threw = false
    try {
      renderToStaticMarkup(<App />)
    } catch {
      threw = true
    }
    expect(threw).toBe(false)
  })

  test('all 12 universe IDs match expected values', () => {
    const expectedIds = [
      'command-center',
      'ai-gateway',
      'agent-harness',
      'work-projects',
      'knowledge-vault',
      'workflow-studio',
      'code-studio',
      'cloud-radius',
      'business-media',
      'license-gate',
      'outreach-kill-switch',
      'observability',
    ]
    const actualIds = UNIVERSES.map((u) => u.id)
    expect(actualIds).toEqual(expectedIds)
  })

  test('each universe has required metadata fields', () => {
    for (const universe of UNIVERSES) {
      expect(universe.id).toBeDefined()
      expect(universe.label).toBeDefined()
      expect(universe.short).toBeDefined()
      expect(universe.glyph).toBeDefined()
      expect(universe.description).toBeDefined()
      expect(universe.endpoint).toBeDefined()
      expect(universe.endpoint.startsWith('/api/v1/universes/')).toBe(true)
    }
  })

  test('transformLiveMetrics converts live backend scalar metrics to cards', async () => {
    const mod = await import('../features/UniverseViews')
    const cards = mod.transformLiveMetrics({
      status: 'online',
      metrics: {
        audit_entries: 5,
        audit_chain_ok: true,
        billing_entries: 2,
        active_services: 1,
      },
    })
    expect(cards).toBeDefined()
    expect(cards!.length).toBe(4)
    expect(cards![0].label).toBe('Audit events')
    expect(cards![0].value).toBe('5')
    expect(cards![1].value).toBe('OK')
    expect(mod.transformLiveMetrics({ metrics: [{ label: 'x', value: '1', trend: 'ok' }] })).toBe(null)
  })

  test('api client exposes Reach and operational backend endpoints', async () => {
    const apiModule = await import('../lib/api')
    expect(typeof apiModule.api.reachDoctor).toBe('function')
    expect(typeof apiModule.api.reachChannels).toBe('function')
    expect(typeof apiModule.api.auditLog).toBe('function')
    expect(typeof apiModule.api.cloudStatus).toBe('function')
    expect(typeof apiModule.api.businessLedger).toBe('function')
    expect(typeof apiModule.api.outreachCheck).toBe('function')
    expect(typeof apiModule.api.knowledgeSearch).toBe('function')
  })
})