import { Check } from 'lucide-react';
import { Checkbox as C } from 'radix-ui';
import * as React from 'react';

export function Checkbox(props: React.ComponentProps<typeof C.Root>) {
  return (
    <C.Root
      className="mt-0.5 grid size-[18px] shrink-0 cursor-pointer place-items-center rounded-md border border-[var(--line)] bg-black/25 outline-none transition-colors focus-visible:ring-2 focus-visible:ring-[var(--pink-soft)] data-[state=checked]:border-[var(--pink)] data-[state=checked]:bg-[var(--pink)]"
      {...props}
    >
      <C.Indicator className="text-[var(--ink)]">
        <Check className="size-3.5" strokeWidth={3} />
      </C.Indicator>
    </C.Root>
  );
}
