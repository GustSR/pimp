import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import { SettingsPanel } from './SettingsPanel';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-opener', () => ({
  openUrl: vi.fn(() => Promise.resolve()),
}));

const mockInvoke = vi.mocked(invoke);

function setup(overrides: Partial<Record<string, unknown>> = {}) {
  mockInvoke.mockImplementation(async (cmd: string) => {
    if (cmd === 'get_app_config') {
      return {
        client_id: 'abc123',
        redirect_uri: 'http://127.0.0.1:8080/callback',
        has_secret: true,
        configured: true,
        ...overrides,
      };
    }
    if (cmd === 'get_auth_status') {
      return { configured: true, authenticated: false, login_in_progress: false };
    }
    return undefined;
  });
}

describe('SettingsPanel', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it('carrega o Client ID e a URL de retorno salvos', async () => {
    setup();
    render(<SettingsPanel onClose={() => {}} />);

    await waitFor(() => {
      expect(screen.getByDisplayValue('abc123')).toBeInTheDocument();
    });
    expect(screen.getByDisplayValue('http://127.0.0.1:8080/callback')).toBeInTheDocument();
    expect(screen.getByPlaceholderText('•••••••• salvo')).toBeInTheDocument();
  });

  it('salva com o payload esperado pelo back', async () => {
    setup();
    render(<SettingsPanel onClose={() => {}} />);
    await waitFor(() => expect(screen.getByDisplayValue('abc123')).toBeInTheDocument());

    fireEvent.change(screen.getByDisplayValue('abc123'), { target: { value: 'novo-id' } });
    fireEvent.click(screen.getByRole('button', { name: 'Salvar e conectar' }));

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith('save_app_config', {
        clientId: 'novo-id',
        clientSecret: null,
        redirectUri: 'http://127.0.0.1:8080/callback',
      });
    });
    expect(await screen.findByText(/Salvo\. Abrindo o login/)).toBeInTheDocument();
  });

  it('mostra o erro quando o back recusa', async () => {
    setup();
    mockInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'save_app_config') throw 'A URL de retorno precisa ser http://127.0.0.1:PORTA/callback';
      if (cmd === 'get_app_config') {
        return { client_id: 'abc123', redirect_uri: 'http://localhost:8080/callback', has_secret: false, configured: true };
      }
      return { configured: true, authenticated: false, login_in_progress: false };
    });
    render(<SettingsPanel onClose={() => {}} />);
    await waitFor(() => expect(screen.getByDisplayValue('abc123')).toBeInTheDocument());

    fireEvent.click(screen.getByRole('button', { name: 'Salvar e conectar' }));

    expect(await screen.findByText(/precisa ser http:\/\/127\.0\.0\.1/)).toBeInTheDocument();
  });

  it('mostra o passo a passo e abre o painel do Spotify pelo navegador', async () => {
    setup();
    render(<SettingsPanel onClose={() => {}} />);
    await waitFor(() => expect(screen.getByDisplayValue('abc123')).toBeInTheDocument());

    expect(screen.getByText('Create app')).toBeInTheDocument();
    expect(screen.getByText('http://127.0.0.1:8080/callback', { selector: 'code' })).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Abrir painel do Spotify' }));
    expect(openUrl).toHaveBeenCalledWith('https://developer.spotify.com/dashboard');
  });

  it('fecha com Escape', async () => {
    setup();
    const onClose = vi.fn();
    render(<SettingsPanel onClose={onClose} />);
    await waitFor(() => expect(screen.getByDisplayValue('abc123')).toBeInTheDocument());

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(onClose).toHaveBeenCalled();
  });
});
