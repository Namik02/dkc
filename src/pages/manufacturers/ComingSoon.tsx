import { PageHeader } from "@/components/PageHeader";

export function ComingSoonPage({ manufacturer, teaser }: { manufacturer: string; teaser: string }) {
  return (
    <>
      <PageHeader title={manufacturer} />
      <div className="card coming-soon">
        <div className="coming-soon-icon">🔧</div>
        <h2 style={{ margin: 0 }}>Coming soon</h2>
        <p style={{ color: "var(--dk-text-secondary)", maxWidth: 440 }}>
          {manufacturer} modifications are planned for a future DyNamik release. Research targets
          under consideration: {teaser}.
        </p>
        <p style={{ color: "var(--dk-text-muted)", fontSize: 12.5, maxWidth: 440 }}>
          None of these are available to install yet — their compatibility and licensing have not
          been assessed. See Settings → Licence Information for the current research register.
        </p>
      </div>
    </>
  );
}
