import { useTranslation } from 'react-i18next';

/** 主窗口骨架。T-22 起逐步填充左侧导航与各页面。 */
export default function App(): React.JSX.Element {
  const { t } = useTranslation();

  return (
    <main className="app-shell">
      <h1 className="app-title">{t('app.title')}</h1>
      <p className="app-subtitle">{t('app.subtitle')}</p>
    </main>
  );
}
