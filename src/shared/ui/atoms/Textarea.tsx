import type { ComponentProps } from "react";
import { cva, type VariantProps } from "class-variance-authority";

import { cn } from "@/shared/lib/utils";

const textareaVariants = cva(
  "w-full resize-none text-sm outline-none placeholder:text-current/40 disabled:opacity-50",
  {
    variants: {
      variant: {
        default:
          "rounded-md border border-input bg-background px-3 py-2 focus-visible:ring-[3px] focus-visible:ring-ring/50",
        // Borderless and transparent: blends into whatever surface it sits on.
        ghost: "h-full bg-transparent",
      },
    },
    defaultVariants: { variant: "default" },
  },
);

type TextareaProps = ComponentProps<"textarea"> &
  VariantProps<typeof textareaVariants>;

export function Textarea({ className, variant, ...props }: TextareaProps) {
  return (
    <textarea
      className={cn(textareaVariants({ variant }), className)}
      {...props}
    />
  );
}
