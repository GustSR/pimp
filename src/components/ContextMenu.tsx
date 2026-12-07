import { useEffect, useRef, useState } from 'react';
import './ContextMenu.css';

export interface ContextMenuChoice {
  label: string;
  /** Marca a opção atual (ex.: tamanho escolhido) */
  checked?: boolean;
  onSelect: () => void;
}

export interface ContextMenuItem {
  label: string;
  /** Mostra ✓ na frente (opção ligada) */
  checked?: boolean;
  /** Não pode ser usada agora (ex.: tradução sem IA configurada) */
  disabled?: boolean;
  /** Ação direta ao clicar */
  onSelect?: () => void;
  /** Se existir, o item abre uma cascata com essas opções */
  submenu?: ContextMenuChoice[];
  /** Linha divisória antes deste item */
  divider?: boolean;
}

interface ContextMenuProps {
  x: number;
  y: number;
  items: ContextMenuItem[];
  onClose: () => void;
}

const MENU_WIDTH = 160;
const SUBMENU_WIDTH = 130;
// Altura aproximada do menu inteiro, para a cascata caber dentro da janela
const MENU_HEIGHT_ESTIMATE = 110;

/** Cascatinha aberta com o botão direito. Fecha com clique fora, Esc ou ao sair com o mouse. */
export function ContextMenu({ x, y, items, onClose }: ContextMenuProps) {
  const ref = useRef<HTMLDivElement>(null);
  const [openSub, setOpenSub] = useState<string | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    const onPointer = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) onClose();
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('mousedown', onPointer);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('mousedown', onPointer);
    };
  }, [onClose]);

  // Mantém o menu dentro da janela
  const left = Math.max(4, Math.min(x, window.innerWidth - MENU_WIDTH - 4));
  const top = Math.max(4, Math.min(y, window.innerHeight - MENU_HEIGHT_ESTIMATE));
  // Se a cascata não couber à direita, abre para a esquerda
  const subOpensLeft = left + MENU_WIDTH + SUBMENU_WIDTH > window.innerWidth;

  return (
    <div
      ref={ref}
      className="cm-menu surface"
      role="menu"
      style={{ left, top, width: MENU_WIDTH }}
      onContextMenu={(e) => e.preventDefault()}
      // Some quando o mouse sai do menu. A cascata fica dentro dele, então passar por ela não fecha.
      onMouseLeave={onClose}
    >
      {items.map((item) => {
        const divider = item.divider ? <div className="cm-sep" role="separator" /> : null;
        if (item.submenu) {
          const isOpen = openSub === item.label;
          return (
            <div key={item.label}>
              {divider}
              <div
                className="cm-group"
                onMouseEnter={() => setOpenSub(item.label)}
                onMouseLeave={() => setOpenSub(null)}
              >
              <button
                role="menuitem"
                aria-haspopup="menu"
                aria-expanded={isOpen}
                className="cm-item"
                onClick={() => setOpenSub(isOpen ? null : item.label)}
              >
                <span className="cm-lead" />
                <span className="cm-label">{item.label}</span>
                <span className="cm-arrow">▸</span>
              </button>
              {isOpen && (
                <div role="menu" className={`cm-sub surface ${subOpensLeft ? 'cm-sub--left' : ''}`}>
                  {item.submenu.map((choice) => (
                    <button
                      key={choice.label}
                      role="menuitemradio"
                      aria-checked={!!choice.checked}
                      className="cm-item"
                      onClick={() => {
                        choice.onSelect();
                        onClose();
                      }}
                    >
                      <span className="cm-lead">{choice.checked ? '✓' : ''}</span>
                      <span className="cm-label">{choice.label}</span>
                    </button>
                  ))}
                </div>
              )}
              </div>
            </div>
          );
        }

        return (
          <div key={item.label}>
            {divider}
            <button
              role="menuitem"
              aria-checked={item.checked ?? undefined}
              className="cm-item"
              disabled={item.disabled}
              onClick={() => {
                item.onSelect?.();
                onClose();
              }}
            >
              <span className="cm-lead">{item.checked ? '✓' : ''}</span>
              <span className="cm-label">{item.label}</span>
            </button>
          </div>
        );
      })}
    </div>
  );
}
