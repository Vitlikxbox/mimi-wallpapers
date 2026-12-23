import { X } from 'lucide-react';
import { Dialog as D } from 'radix-ui';
import * as React from 'react';

import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

export const Dialog = D.Root;

type ContentProps = React.ComponentProps<typeof D.Content> & { title: string; closeLabel: string };

/** Центрированное модальное окно с кнопкой ✕, закрытием по Esc и клику на фон. */
export function DialogContent({ title, closeLabel, className, children, ...props }: ContentProps) {
  return (
    <D.Portal>
      <D.Overlay className="fixed inset-0 z-40 bg-[rgba(10,4,14,.6)] backdrop-blur-sm data-[state=open]:animate-[fade_.3s] data-[state=closed]:animate-[fadeout_.2s_forwards]" />
      <D.Content
        aria-describedby={undefined}
        className={cn(
          'fixed left-1/2 top-1/2 z-50 w-[min(480px,92vw)] -translate-x-1/2 -translate-y-1/2 rounded-[22px] border border-[var(--line)] bg-[rgba(30,14,38,.96)] p-6 text-white shadow-2xl outline-none data-[state=open]:animate-[dlgin_.3s_cubic-bezier(.2,.8,.2,1)] data-[state=closed]:animate-[fadeout_.2s_forwards]',
          className,
        )}
        {...props}
      >
        <D.Title className="mb-3.5 pr-9 text-lg font-bold">{title}</D.Title>
        <D.Close asChild>
          <Button size="icon" aria-label={closeLabel} className="absolute right-3.5 top-3.5 hover:rotate-90">
            <X className="size-[18px]" />
          </Button>
        </D.Close>
        {children}
      </D.Content>
    </D.Portal>
  );
}
