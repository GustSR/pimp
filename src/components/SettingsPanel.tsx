import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import './SettingsPanel.css';

const SPOTIFY_DASHBOARD = 'https://developer.spotify.com/dashboard';

interface AppConfigView {
  client_id: string;
  redirect_uri: string;
  has_secret: boolean;
  configured: boolean;
}

interface AuthStatus {
  configured: boolean;
  authenticated: boolean;
  login_in_progress: boolean;
}

interface Message {
  kind: 'ok' | 'error';
  text: string;
}

const DEFAULT_REDIRECT = 'http://127.0.0.1:8080/callback';

function errorText(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e instanceof Error) return e.message;
  try {
    return JSON.stringify(e);
  } catch {
    return 'Erro desconhecido';
  }
}

export function SettingsPanel({ onClose }: { onClose: () => void }) {
  const [clientId, setClientId] = useState('');
  const [secret, setSecret] = useState('');
  const [redirect, setRedirect] = useState(DEFAULT_REDIRECT);
  const [hasSecret, setHasSecret] = useState(false);
  const [status, setStatus] = useState<AuthStatus | null>(null);
  const [message, setMessage] = useState<Message | null>(null);
  const [busy, setBusy] = useState(false);
  const [tab, setTab] = useState<'spotify' | 'ai'>('spotify');

  // Tradução por IA (formato padrão da OpenAI)
  const [aiBase, setAiBase] = useState('https://api.openai.com/v1');
  const [aiModel, setAiModel] = useState('gpt-4o-mini');
  const [aiKey, setAiKey] = useState('');
  const [aiHasKey, setAiHasKey] = useState(false);
  const [aiMessage, setAiMessage] = useState<Message | null>(null);
  const [aiModels, setAiModels] = useState<string[]>([]);

  useEffect(() => {
    invoke<{ base_url: string; model: string; has_key: boolean }>('get_translation_config')
      .then((cfg) => {
        if (!cfg) return;
        setAiBase(cfg.base_url || 'https://api.openai.com/v1');
        setAiModel(cfg.model || 'gpt-4o-mini');
        setAiHasKey(!!cfg.has_key);
      })
      .catch(() => undefined);
  }, []);

  const saveAi = async () => {
    setAiMessage(null);
    try {
      await invoke('save_translation_config', {
        baseUrl: aiBase,
        model: aiModel,
        apiKey: aiKey || null,
      });
      if (aiKey) setAiHasKey(true);
      setAiKey('');
      setAiMessage({ kind: 'ok', text: 'IA salva.' });
    } catch (e) {
      setAiMessage({ kind: 'error', text: errorText(e) });
    }
  };

  // Busca os modelos disponíveis no endereço informado (padrão OpenAI: GET /models)
  const fetchModels = async () => {
    setAiMessage({ kind: 'ok', text: 'Buscando modelos…' });
    try {
      const list = await invoke<string[]>('list_ai_models', {
        baseUrl: aiBase,
        apiKey: aiKey || null,
      });
      setAiModels(list);
      setAiMessage({ kind: 'ok', text: `${list.length} modelos. Escolha na lista ou digite o nome.` });
    } catch (e) {
      setAiMessage({ kind: 'error', text: errorText(e) });
    }
  };

  const testAi = async () => {
    setAiMessage({ kind: 'ok', text: 'Testando…' });
    try {
      const sample = await invoke<string>('test_translation');
      setAiMessage({ kind: 'ok', text: `Funcionou: “${sample}”` });
    } catch (e) {
      setAiMessage({ kind: 'error', text: errorText(e) });
    }
  };

  useEffect(() => {
    invoke<AppConfigView>('get_app_config')
      .then((cfg) => {
        setClientId(cfg.client_id);
        setRedirect(cfg.redirect_uri || DEFAULT_REDIRECT);
        setHasSecret(cfg.has_secret);
      })
      .catch((e) => setMessage({ kind: 'error', text: errorText(e) }));
  }, []);

  const refreshStatus = useCallback(() => {
    invoke<AuthStatus>('get_auth_status')
      .then(setStatus)
      .catch(() => undefined);
  }, []);

  // Acompanha o login enquanto o painel está aberto
  useEffect(() => {
    refreshStatus();
    const id = window.setInterval(refreshStatus, 1500);
    return () => window.clearInterval(id);
  }, [refreshStatus]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  const save = async () => {
    setBusy(true);
    setMessage(null);
    try {
      await invoke('save_app_config', {
        clientId,
        clientSecret: secret || null,
        redirectUri: redirect,
      });
      if (secret) setHasSecret(true);
      setSecret('');
      setMessage({ kind: 'ok', text: 'Salvo. Abrindo o login do Spotify no navegador…' });
      refreshStatus();
    } catch (e) {
      setMessage({ kind: 'error', text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  const login = async () => {
    setBusy(true);
    setMessage(null);
    try {
      await invoke('start_spotify_login');
      setMessage({ kind: 'ok', text: 'Abrindo o navegador para autorizar…' });
      refreshStatus();
    } catch (e) {
      setMessage({ kind: 'error', text: errorText(e) });
    } finally {
      setBusy(false);
    }
  };

  let state: { tone: 'ok' | 'wait' | 'idle'; text: string };
  if (status?.authenticated) {
    state = { tone: 'ok', text: 'Conectado ao Spotify' };
  } else if (status?.login_in_progress) {
    state = { tone: 'wait', text: 'Aguardando autorização no navegador…' };
  } else if (status?.configured) {
    state = { tone: 'idle', text: 'Configurado, mas não conectado' };
  } else {
    state = { tone: 'idle', text: 'Informe o Client ID para conectar' };
  }

  const canSave = clientId.trim().length > 0 && !busy;

  return (
    <div className="sp-overlay surface" role="dialog" aria-label="Configurações do LetrasPIP">
      <div className="sp-card">
        <header className="sp-header">
          <h2 className="sp-title">Configurações</h2>
          <button className="sp-close" onClick={onClose} aria-label="Fechar">
            ×
          </button>
        </header>

        <nav className="sp-tabs" role="tablist">
          <button
            role="tab"
            aria-selected={tab === 'spotify'}
            className={`sp-tab ${tab === 'spotify' ? 'sp-tab--on' : ''}`}
            onClick={() => setTab('spotify')}
          >
            Spotify
          </button>
          <button
            role="tab"
            aria-selected={tab === 'ai'}
            className={`sp-tab ${tab === 'ai' ? 'sp-tab--on' : ''}`}
            onClick={() => setTab('ai')}
          >
            Tradução com IA
          </button>
        </nav>

        {tab === 'spotify' && (
          <section className="sp-pane" role="tabpanel">
            <p className={`sp-status sp-status--${state.tone}`}>
              <span className="sp-dot" />
              {state.text}
            </p>

            <label className="sp-field">
              <span>Client ID</span>
              <input
                value={clientId}
                onChange={(e) => setClientId(e.target.value)}
                placeholder="Cole o Client ID do app"
                spellCheck={false}
              />
            </label>

            <div className="sp-row">
              <label className="sp-field">
                <span>Client Secret</span>
                <input
                  type="password"
                  value={secret}
                  onChange={(e) => setSecret(e.target.value)}
                  placeholder={hasSecret ? '•••••••• salvo' : 'Client Secret'}
                  spellCheck={false}
                />
              </label>
              <label className="sp-field">
                <span>URL de retorno</span>
                <input value={redirect} onChange={(e) => setRedirect(e.target.value)} spellCheck={false} />
              </label>
            </div>

            <details className="sp-guide">
              <summary>Como conseguir o Client ID (passo a passo)</summary>
              <ol>
                <li>
                  Clique em <b>Abrir painel do Spotify</b> e entre com a sua conta.
                </li>
                <li>
                  Clique em <b>Create app</b> e dê um nome, por exemplo <i>LetrasPIP</i>.
                </li>
                <li>
                  Em <b>Redirect URIs</b>, cole exatamente <code>http://127.0.0.1:8080/callback</code> e
                  clique em <b>Add</b>.
                </li>
                <li>
                  Em <b>Which API/SDKs</b>, marque <b>Web API</b> e salve.
                </li>
                <li>
                  Abra o app criado, vá em <b>Settings</b>, copie o <b>Client ID</b> e clique em{' '}
                  <b>View client secret</b> para copiar o secret.
                </li>
                <li>
                  Cole os campos aqui e clique em <b>Salvar e conectar</b>.
                </li>
              </ol>
              <p className="sp-guide-note">
                A conta que cria o app precisa de Premium. Se o app estiver em modo de desenvolvimento,
                adicione a sua conta em <b>User Management</b>.
              </p>
              <button
                className="sp-btn sp-btn--ghost sp-guide-link"
                onClick={() => openUrl(SPOTIFY_DASHBOARD).catch(() => undefined)}
              >
                Abrir painel do Spotify
              </button>
            </details>

            <footer className="sp-footer">
              <p className={`sp-message ${message ? `sp-message--${message.kind}` : ''}`}>
                {message?.text ?? 'Cadastre a URL de retorno no painel do Spotify.'}
              </p>
              <div className="sp-actions">
                <button className="sp-btn sp-btn--ghost" onClick={login} disabled={busy || !status?.configured}>
                  Entrar
                </button>
                <button className="sp-btn sp-btn--primary" onClick={save} disabled={!canSave}>
                  Salvar e conectar
                </button>
              </div>
            </footer>
          </section>
        )}

        {tab === 'ai' && (
          <section className="sp-pane" role="tabpanel">
            <p className="sp-ai-hint">
              Qualquer serviço que siga o padrão da OpenAI (OpenAI, OpenRouter e outros). Escolha o endereço,
              informe a chave e o modelo.
            </p>

            <label className="sp-field">
              <span>Endereço</span>
              <input value={aiBase} onChange={(e) => setAiBase(e.target.value)} spellCheck={false} />
            </label>

            <label className="sp-field">
              <span>Chave</span>
              <input
                type="password"
                value={aiKey}
                onChange={(e) => setAiKey(e.target.value)}
                placeholder={aiHasKey ? '•••••••• salva' : 'Cole a chave da IA'}
                spellCheck={false}
              />
            </label>

            <label className="sp-field">
              <span>Modelo</span>
              <input
                value={aiModel}
                onChange={(e) => setAiModel(e.target.value)}
                list="ai-models"
                placeholder="Busque a lista ou digite o nome"
                spellCheck={false}
              />
              <datalist id="ai-models">
                {aiModels.map((m) => (
                  <option key={m} value={m} />
                ))}
              </datalist>
            </label>

            <footer className="sp-footer">
              <p className={`sp-message ${aiMessage ? `sp-message--${aiMessage.kind}` : ''}`}>
                {aiMessage?.text ?? 'Sem IA configurada, a tradução fica desligada.'}
              </p>
              <div className="sp-actions">
                <button className="sp-btn sp-btn--ghost" onClick={fetchModels} disabled={!aiBase.trim()}>
                  Buscar modelos
                </button>
                <button className="sp-btn sp-btn--ghost" onClick={testAi} disabled={!aiHasKey && !aiKey}>
                  Testar
                </button>
                <button className="sp-btn sp-btn--primary" onClick={saveAi} disabled={!aiBase.trim() || !aiModel.trim()}>
                  Salvar IA
                </button>
              </div>
            </footer>
          </section>
        )}
      </div>
    </div>
  );
}
