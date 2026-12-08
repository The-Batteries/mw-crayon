declare module 'bun:test' {
  export function describe(name: string, fn: () => void | Promise<void>): void
  export function test(name: string, fn: () => void | Promise<void>): void
  export function it(name: string, fn: () => void | Promise<void>): void
  export function beforeEach(fn: () => void | Promise<void>): void
  export function afterEach(fn: () => void | Promise<void>): void
  export function expect<T>(actual: T): {
    toBe(expected: unknown): void
    toEqual(expected: unknown): void
    toContain(expected: string): void
    toHaveLength(expected: number): void
    toBeTruthy(): void
    toBeDefined(): void
  }
}
