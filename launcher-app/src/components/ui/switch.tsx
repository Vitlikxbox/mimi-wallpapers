import { Switch as S } from 'radix-ui';
import * as React from 'react';

export function Switch(props: React.ComponentProps<typeof S.Root>) {
  return (
    <S.Root
      className="relative h-[22px] w-[38px] shrink-0 cursor-pointer rounded-full bg-[var(--line)] outline-none transition-colors focus-visible:ring-2 focus-visible:ring-[var(--pink-soft)] data-[state=checked]:bg-[var(--pink)]"
      {...props}
    >
      <S.Thumb className="block size-4 translate-x-[3px] rounded-full bg-white transition-transform data-[state=checked]:translate-x-[19px] data-[state=checked]:bg-[var(--ink)]" />
    </S.Root>
  );
}
