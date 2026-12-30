import type { Transition } from "framer-motion";

/**
 * Motion tokens adapted from /home/cyclone/Documents/figcraft/Countimo.figcraft:
 * - Primary navigate: smartAnimate 450ms easeInOut (tuned to 360ms for crisp daily ERP feel)
 * - Directional push: push left 250ms easeOut
 * - Popovers / notifications: dissolve 200ms easeOut
 * - Overlays / AI drawer / modals: dissolve 180ms easeOut
 */
export const MOTION_EASING = {
  smartAnimate: [0.42, 0, 0.58, 1] as const,
  easeOut: [0, 0, 0.2, 1] as const,
};

export const PAGE_TRANSITION: Transition = {
  duration: 0.14,
  ease: MOTION_EASING.easeOut,
};

export const TAB_TRANSITION: Transition = {
  duration: 0.16,
  ease: MOTION_EASING.easeOut,
};

export const POPOVER_TRANSITION: Transition = {
  duration: 0.2,
  ease: MOTION_EASING.easeOut,
};

export const OVERLAY_TRANSITION: Transition = {
  duration: 0.18,
  ease: MOTION_EASING.easeOut,
};

export const PILL_SPRING: Transition = {
  type: "spring",
  stiffness: 420,
  damping: 36,
  mass: 0.8,
};
