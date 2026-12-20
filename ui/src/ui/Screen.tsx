import type { ReactNode } from "react";

/** The frame of a screen: a title and the content. Knows nothing about the core. */
export function Screen({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main>
      <h1>{title}</h1>
      {children}
    </main>
  );
}
