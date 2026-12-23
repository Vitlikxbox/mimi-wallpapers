import { cva, type VariantProps } from 'class-variance-authority';
import { Slot } from 'radix-ui';
import * as React from 'react';

import { cn } from '@/lib/utils';

const buttonVariants = cva(
  'inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-xl border text-sm font-semibold transition-[background,transform,box-shadow,opacity] duration-200 active:scale-[.96] disabled:pointer-events-none disabled:opacity-40 outline-none focus-visible:ring-2 focus-visible:ring-[var(--pink-soft)] cursor-pointer',
  {
    variants: {
      variant: {
        default: 'border-[var(--pink)] bg-[var(--pink)] text-[var(--ink)] hover:-translate-y-px hover:bg-[#ffa9d8] hover:shadow-[0_8px_24px_rgba(247,140,200,.4)]',
        ghost: 'border-[var(--line)] bg-white/[.07] text-white hover:bg-white/15',
        link: 'border-0 bg-transparent p-0 font-medium text-[#ffb3dc] underline',
      },
      size: { default: 'px-4 py-2.5', lg: 'w-full p-3', icon: 'size-[34px] rounded-full p-0' },
    },
    defaultVariants: { variant: 'ghost', size: 'default' },
  },
);

type Props = React.ComponentProps<'button'> & VariantProps<typeof buttonVariants> & { asChild?: boolean };

export function Button({ className, variant, size, asChild, ...props }: Props) {
  const Comp = asChild ? Slot.Root : 'button';
  return <Comp className={cn(buttonVariants({ variant, size }), className)} {...props} />;
}
