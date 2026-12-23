import * as React from 'react';

import { cn } from '@/lib/utils';

export function Input({ className, ...props }: React.ComponentProps<'input'>) {
  return (
    <input
      className={cn(
        'min-w-0 flex-1 rounded-xl border border-[var(--line)] bg-black/25 px-3.5 py-2.5 text-sm text-white outline-none transition-colors placeholder:text-[var(--muted)]/70 focus-visible:border-[var(--pink)]',
        className,
      )}
      {...props}
    />
  );
}
