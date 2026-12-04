import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import App from '../App';
import '../i18n';

describe('App', () => {
  it('渲染应用标题', () => {
    render(<App />);
    expect(screen.getByRole('heading', { name: 'Facet' })).toBeInTheDocument();
  });
});
