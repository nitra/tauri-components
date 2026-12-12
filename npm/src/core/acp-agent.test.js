import { beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { createAcpSession } from './acp-agent.js'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }))

describe('ACP session configuration', () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset()
    vi.mocked(invoke).mockResolvedValue('session-1')
  })

  it('passes the configured level and isolated workspace to the native adapter', async () => {
    const result = await createAcpSession({
      agentKind: 'codex',
      tier: 'medium',
      cwd: '/unused',
      isolatedWorkspace: true,
      mcpBridgeUrl: 'http://127.0.0.1:1234'
    })

    expect(result).toEqual({ sessionKey: 'session-1', agentKind: 'codex' })
    expect(invoke).toHaveBeenCalledWith('plugin:agent|acp_spawn_agent', {
      args: {
        kind: 'codex',
        tier: 'medium',
        cwd: '/unused',
        mcpBridgeUrl: 'http://127.0.0.1:1234',
        allowFs: false,
        allowTerminal: false,
        isolatedWorkspace: true
      }
    })
  })
})
