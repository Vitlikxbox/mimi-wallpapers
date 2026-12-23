import { Slider as S } from 'radix-ui';
import * as React from 'react';

import { cn } from '@/lib/utils';

export function Slider({ className, ...props }: React.ComponentProps<typeof S.Root>) {
  return (
    <S.Root className={cn('relative flex h-5 w-full touch-none select-none items-center', className)} {...props}>
      <S.Track className="relative h-1.5 grow rounded-full bg-[var(--line)]">
        <S.Range className="absolute h-full rounded-full bg-[var(--pink)]" />
      </S.Track>
      <S.Thumb className="block size-4 cursor-grab rounded-full bg-[var(--pink-soft)] shadow outline-none transition-transform hover:scale-125 focus-visible:ring-2 focus-visible:ring-white active:cursor-grabbing" />
    </S.Root>
  );
}
