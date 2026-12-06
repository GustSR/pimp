import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { ContextMenu } from './ContextMenu';

describe('ContextMenu', () => {
  it('mostra a opção Configurações e dispara a ação ao clicar', () => {
    const onSelect = vi.fn();
    const onClose = vi.fn();
    render(
      <ContextMenu x={10} y={20} onClose={onClose} items={[{ label: 'Configurações', onSelect }]} />,
    );

    fireEvent.click(screen.getByRole('menuitem', { name: 'Configurações' }));
    expect(onSelect).toHaveBeenCalledTimes(1);
    expect(onClose).toHaveBeenCalled();
  });

  it('fecha com Escape', () => {
    const onClose = vi.fn();
    render(<ContextMenu x={0} y={0} onClose={onClose} items={[{ label: 'Configurações', onSelect: () => {} }]} />);
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(onClose).toHaveBeenCalled();
  });

  it('abre a cascata de tamanho, marca a opção atual e aplica a escolhida', () => {
    const onMedio = vi.fn();
    const onGrande = vi.fn();
    const onClose = vi.fn();
    render(
      <ContextMenu
        x={0}
        y={0}
        onClose={onClose}
        items={[
          {
            label: 'Tamanho',
            submenu: [
              { label: 'Médio', checked: true, onSelect: onMedio },
              { label: 'Grande', checked: false, onSelect: onGrande },
            ],
          },
        ]}
      />,
    );

    expect(screen.queryByRole('menuitemradio', { name: /Grande/ })).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('menuitem', { name: /Tamanho/ }));
    expect(screen.getByRole('menuitemradio', { name: /Médio/ })).toHaveAttribute('aria-checked', 'true');

    fireEvent.click(screen.getByRole('menuitemradio', { name: /Grande/ }));
    expect(onGrande).toHaveBeenCalledTimes(1);
    expect(onMedio).not.toHaveBeenCalled();
    expect(onClose).toHaveBeenCalled();
  });

  it('fecha quando o mouse sai da cascatinha', () => {
    const onClose = vi.fn();
    const { container } = render(
      <ContextMenu x={0} y={0} onClose={onClose} items={[{ label: 'Configurações', onSelect: () => {} }]} />,
    );
    fireEvent.mouseLeave(container.querySelector('.cm-menu') as Element);
    expect(onClose).toHaveBeenCalled();
  });
});
