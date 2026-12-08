import * as React from 'react'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { UNIVERSES, UniverseViews, type UniverseId } from '@/features/UniverseViews'

// MoonWitness crescent + prism SVG emblem (inline)
const MoonWitnessEmblem = () => (
  <svg
    width="28"
    height="28"
    viewBox="0 0 28 28"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
    className="text-primary"
  >
    {/* Crescent moon */}
    <path
      d="M14 2C7.92487 2 3 6.92487 3 13C3 19.0751 7.92487 24 14 24C20.0751 24 25 19.0751 25 13C25 6.92487 20.0751 2 14 2Z"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
    {/* Inner crescent */}
    <path
      d="M14 4C18.4183 4 22 7.58172 22 12C22 16.4183 18.4183 20 14 20C9.58172 20 6 16.4183 6 12C6 7.58172 9.58172 4 14 4Z"
      stroke="currentColor"
      strokeWidth="1"
      strokeLinecap="round"
      strokeLinejoin="round"
      opacity="0.6"
    />
    {/* Prism triangle */}
    <path
      d="M14 7L10 17H18L14 7Z"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
    />
    {/* Prism light beam */}
    <path
      d="M14 17V22"
      stroke="currentColor"
      strokeWidth="1"
      strokeLinecap="round"
    />
    {/* Refracted rays */}
    <path
      d="M12 20L10 22M14 20L14 22M16 20L18 22"
      stroke="currentColor"
      strokeWidth="0.75"
      strokeLinecap="round"
      opacity="0.7"
    />
  </svg>
)

interface PaletteItem {
  id: UniverseId
  label: string
  glyph: string
  description: string
}

const PALETTE_ITEMS: PaletteItem[] = UNIVERSES.map((u) => ({
  id: u.id,
  label: u.label,
  glyph: u.glyph,
  description: u.description,
}))

const THEME_ITEM: PaletteItem = {
  id: 'command-center' as UniverseId,
  label: 'Toggle theme',
  glyph: '◐',
  description: 'Switch between light and dark shell themes',
}

export default function App() {
  const [universe, setUniverse] = React.useState<UniverseId>('command-center')
  const [paletteOpen, setPaletteOpen] = React.useState(false)
  const [query, setQuery] = React.useState('')
  const [activeIndex, setActiveIndex] = React.useState(0)
  const [theme, setTheme] = React.useState<'light' | 'dark'>('dark')
  const [org, setOrg] = React.useState('MoonWitness Labs')
  const [workspace, setWorkspace] = React.useState('Default workspace')
  const [online, setOnline] = React.useState(() =>
    typeof navigator !== 'undefined' ? navigator.onLine : true
  )

  React.useEffect(() => {
    if (typeof document !== 'undefined') {
      document.documentElement.classList.toggle('dark', theme === 'dark')
    }
  }, [theme])

  React.useEffect(() => {
    if (typeof navigator === 'undefined') return
    const sync = () => setOnline(navigator.onLine)
    sync()
    window.addEventListener('online', sync)
    window.addEventListener('offline', sync)
    return () => {
      window.removeEventListener('online', sync)
      window.removeEventListener('offline', sync)
    }
  }, [])

  React.useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault()
        setPaletteOpen((open) => !open)
        setQuery('')
        setActiveIndex(0)
      }
      if (event.key === 'Escape') {
        setPaletteOpen(false)
      }
    }
    if (typeof document !== 'undefined') {
      document.addEventListener('keydown', onKeyDown)
      return () => document.removeEventListener('keydown', onKeyDown)
    }
  }, [])

  const items = React.useMemo(() => {
    const all: PaletteItem[] = [THEME_ITEM, ...PALETTE_ITEMS]
    const q = query.trim().toLowerCase()
    if (!q) return all
    return all.filter((item) => `${item.label} ${item.description}`.toLowerCase().includes(q))
  }, [query])

  const selectedItem = items[Math.min(activeIndex, Math.max(items.length - 1, 0))]

  function toggleTheme() {
    setTheme((current) => (current === 'dark' ? 'light' : 'dark'))
  }

  function navigate(id: UniverseId) {
    setUniverse(id)
    setPaletteOpen(false)
    setQuery('')
    setActiveIndex(0)
  }

  function activateItem(item: PaletteItem | undefined) {
    if (!item) return
    if (item === THEME_ITEM) {
      toggleTheme()
      setPaletteOpen(false)
      return
    }
    navigate(item.id)
  }

  function onPaletteKeyDown(event: React.KeyboardEvent<HTMLInputElement>) {
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      setActiveIndex((i) => (items.length ? (i + 1) % items.length : 0))
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      setActiveIndex((i) => (items.length ? (i - 1 + items.length) % items.length : 0))
    } else if (event.key === 'Enter') {
      event.preventDefault()
      activateItem(selectedItem)
    } else if (event.key === 'Escape') {
      event.preventDefault()
      setPaletteOpen(false)
    }
  }

  return (
    <div className="min-h-screen bg-background text-foreground">
      <a
        href="#crayon-main"
        className="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-50 focus:rounded focus:bg-primary focus:px-3 focus:py-2 focus:text-primary-foreground"
      >
        Skip to main content
      </a>

      <header role="banner" className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
        <div className="flex flex-wrap items-center gap-3 px-4 py-3">
          <div className="flex items-center gap-2">
            <MoonWitnessEmblem />
            <div>
              <div className="text-sm font-semibold leading-tight">CRAYON Unified Shell</div>
              <div className="text-[11px] text-muted-foreground">MoonWitness · 12 universes</div>
            </div>
          </div>

          <div className="ml-4 flex items-center gap-2 border-l pl-4">
            <span className="text-[10px] font-semibold uppercase tracking-wider text-muted-foreground" aria-hidden="true">MoonWitness</span>
            <span className="text-[10px] text-muted-foreground" aria-hidden="true">×</span>
            <a
              href="https://A-L-L-A-H.com"
              target="_blank"
              rel="noopener noreferrer"
              className="text-[10px] font-mono text-primary hover:underline"
              aria-label="Visit A-L-L-A-H.com"
            >
              A-L-L-A-H.com
            </a>
          </div>

          <div className="ml-auto flex flex-wrap items-center gap-2">
            <label className="sr-only" htmlFor="org-switcher">Organization</label>
            <select
              id="org-switcher"
              aria-label="Organization"
              className="h-9 rounded-md border border-input bg-background px-2 text-xs"
              value={org}
              onChange={(event) => setOrg(event.target.value)}
            >
              <option>MoonWitness Labs</option>
              <option>CRAYON Collective</option>
              <option>Sandbox Org</option>
            </select>

            <label className="sr-only" htmlFor="workspace-switcher">Workspace</label>
            <select
              id="workspace-switcher"
              aria-label="Workspace"
              className="h-9 rounded-md border border-input bg-background px-2 text-xs"
              value={workspace}
              onChange={(event) => setWorkspace(event.target.value)}
            >
              <option>Default workspace</option>
              <option>Research workspace</option>
              <option>Client workspace</option>
            </select>

            <Button
              type="button"
              variant="outline"
              size="sm"
              aria-label="Toggle theme"
              aria-pressed={theme === 'dark'}
              onClick={toggleTheme}
            >
              {theme === 'dark' ? '☀' : '☾'} <span className="ml-1">Theme</span>
            </Button>

            <Button
              type="button"
              size="sm"
              aria-label="Open command palette"
              aria-keyshortcuts="Control+K Meta+K"
              aria-haspopup="dialog"
              aria-expanded={paletteOpen}
              aria-controls="command-palette"
              onClick={() => {
                setPaletteOpen(true)
                setQuery('')
                setActiveIndex(0)
              }}
            >
              ⌘K <span className="ml-1">Command palette</span>
            </Button>

            <div role="status" aria-label="Server readiness" className="flex items-center gap-1.5 rounded-md border px-2 py-1 text-xs">
              <span className={`h-2 w-2 rounded-full ${online ? 'bg-emerald-500' : 'bg-destructive'}`} aria-hidden="true" />
              <Badge variant={online ? 'default' : 'destructive'}>{online ? 'Server ready' : 'Server offline'}</Badge>
            </div>
          </div>
        </div>
      </header>

      <div className="flex min-h-[calc(100vh-57px)]">
        <nav aria-label="Universe navigation" className="w-60 shrink-0 border-r bg-muted/20 p-3">
          <div className="mb-3 px-2 text-[11px] font-semibold uppercase tracking-widest text-muted-foreground">Universes</div>
          <ul className="space-y-1">
            {UNIVERSES.map((item) => {
              const active = item.id === universe
              return (
                <li key={item.id}>
                  <button
                    type="button"
                    data-universe={item.id}
                    aria-current={active ? 'page' : undefined}
                    onClick={() => navigate(item.id)}
                    className={`flex w-full items-center gap-2 rounded-md px-2 py-2 text-left text-sm transition-colors ${active ? 'bg-primary text-primary-foreground' : 'hover:bg-accent hover:text-accent-foreground'}`}
                  >
                    <span aria-hidden="true" className="w-5 text-center">{item.glyph}</span>
                    <span>{item.label}</span>
                  </button>
                </li>
              )
            })}
          </ul>
          <div className="mt-5 rounded-md border bg-background p-3 text-[11px] text-muted-foreground">
            <div className="font-semibold text-foreground">{org}</div>
            <div className="mt-1">{workspace}</div>
          </div>
        </nav>

        <main id="crayon-main" aria-label="Universe workspace" className="min-w-0 flex-1 p-4 md:p-6">
          <UniverseViews universe={universe} />
        </main>
      </div>

      {paletteOpen ? (
        <div className="fixed inset-0 z-50 flex items-start justify-center bg-background/70 p-4 pt-[12vh] backdrop-blur">
          <div
            id="command-palette"
            role="dialog"
            aria-modal="true"
            aria-labelledby="command-palette-title"
            className="w-full max-w-xl overflow-hidden rounded-xl border bg-popover text-popover-foreground shadow-xl"
          >
            <h2 id="command-palette-title" className="sr-only">Command palette</h2>
            <div className="border-b p-3">
              <label className="sr-only" htmlFor="command-palette-input">Search commands and universes</label>
              <Input
                id="command-palette-input"
                autoFocus
                role="combobox"
                aria-autocomplete="list"
                aria-expanded="true"
                aria-controls="command-palette-list"
                aria-activedescendant={selectedItem ? `palette-option-${items.indexOf(selectedItem)}` : undefined}
                placeholder="Search universes or run a command…"
                value={query}
                onChange={(event) => {
                  setQuery(event.target.value)
                  setActiveIndex(0)
                }}
                onKeyDown={onPaletteKeyDown}
              />
            </div>
            <ul id="command-palette-list" role="listbox" aria-label="Commands and universes" className="max-h-80 overflow-auto p-2">
              {items.length === 0 ? (
                <li className="px-3 py-6 text-center text-sm text-muted-foreground">No matches</li>
              ) : (
                items.map((item, index) => (
                  <li
                    key={`${item.label}-${index}`}
                    id={`palette-option-${index}`}
                    role="option"
                    aria-selected={index === activeIndex}
                    className={`flex cursor-pointer items-start gap-3 rounded-md px-3 py-2 text-sm ${index === activeIndex ? 'bg-accent text-accent-foreground' : ''}`}
                    onMouseEnter={() => setActiveIndex(index)}
                    onClick={() => activateItem(item)}
                  >
                    <span aria-hidden="true" className="w-5 text-center">{item.glyph}</span>
                    <span>
                      <span className="block font-medium">{item.label}</span>
                      <span className="block text-xs text-muted-foreground">{item.description}</span>
                    </span>
                  </li>
                ))
              )}
            </ul>
            <div className="border-t px-3 py-2 text-[11px] text-muted-foreground">
              ↑↓ navigate · Enter select · Esc close · Ctrl+K toggle
            </div>
          </div>
        </div>
      ) : null}
    </div>
  )
}
