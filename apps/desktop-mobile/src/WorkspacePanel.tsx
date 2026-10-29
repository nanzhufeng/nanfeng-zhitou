import { useState, type ReactNode } from 'react';

/** Lazily visit a module, then retain its drafts until the identity/vault unmounts it. */
export function WorkspacePanel({ active, children, preload=false }: { active: boolean; children: ReactNode; preload?:boolean }) {
  const [visited, setVisited] = useState(active||preload);
  if (active && !visited) setVisited(true);
  if (!active && !visited) return null;
  return <div className="workspace-domain-panel" hidden={!active}>{children}</div>;
}
