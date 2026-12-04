/*
 * Static prototype interactions: screen switching, library tabs, mobile layout
 * preview, mini player, blocked tags and search sheet.
 * All icon paths are the Material icons bundled with the Compose app
 * (24x24 viewBox, filled paths).
 */

const ICONS = {
  search: "M15.5 14 h-0.79 l-0.28 -0.27 c1.2 -1.4 1.82 -3.31 1.48 -5.34 c-0.47 -2.78 -2.79 -5 -5.59 -5.34 c-4.23 -0.52 -7.79 3.04 -7.27 7.27 c0.34 2.8 2.56 5.12 5.34 5.59 c2.03 0.34 3.94 -0.28 5.34 -1.48 l0.27 0.28 v0.79 l4.25 4.25 c0.41 0.41 1.08 0.41 1.49 0 c0.41 -0.41 0.41 -1.08 0 -1.49 L15.5 14 Z M9.5 14 C7.01 14 5 11.99 5 9.5 S7.01 5 9.5 5 S14 7.01 14 9.5 S11.99 14 9.5 14 Z",
  history: "M13 3 c-4.97 0 -9 4.03 -9 9 L1 12 l3.89 3.89 l0.07 0.14 L9 12 L6 12 c0 -3.87 3.13 -7 7 -7 s7 3.13 7 7 s-3.13 7 -7 7 c-1.93 0 -3.68 -0.79 -4.94 -2.06 l-1.42 1.42 C8.27 19.99 10.51 21 13 21 c4.97 0 9 -4.03 9 -9 s-4.03 -9 -9 -9 Z M12 8 v5 l4.25 2.52 l0.77 -1.28 l-3.52 -2.09 L13.5 8 Z",
  heart: "M16.5 3 c-1.74 0 -3.41 0.81 -4.5 2.09 C10.91 3.81 9.24 3 7.5 3 C4.42 3 2 5.42 2 8.5 c0 3.78 3.4 6.86 8.55 11.54 L12 21.35 l1.45 -1.32 C18.6 15.36 22 12.28 22 8.5 C22 5.42 19.58 3 16.5 3 Z M12.1 18.55 l-0.1 0.1 l-0.1 -0.1 C7.14 14.24 4 11.39 4 8.5 C4 6.5 5.5 5 7.5 5 c1.54 0 3.04 0.99 3.57 2.36 h1.87 C13.46 5.99 14.96 5 16.5 5 c2 0 3.5 1.5 3.5 3.5 c0 2.89 -3.14 5.74 -7.9 10.05 Z",
  heartFilled: "M12 21.35 l-1.45 -1.32 C5.4 15.36 2 12.28 2 8.5 C2 5.42 4.42 3 7.5 3 c1.74 0 3.41 0.81 4.5 2.09 C13.09 3.81 14.76 3 16.5 3 C19.58 3 22 5.42 22 8.5 c0 3.78 -3.4 6.86 -8.55 11.54 L12 21.35 Z",
  download: "M19 9 h-4 L15 3 L9 3 v6 L5 9 l7 7 l7 -7 Z M11 11 L11 5 h2 v6 h1.17 L12 13.17 L9.83 11 L11 11 Z M5 18 h14 v2 L5 20 Z",
  downloadDone: "M5 18 h14 v2 L5 20 v-2 Z M9.6 15.3 L5 10.7 l2 -1.9 l2.6 2.6 L17 4 l2 2 l-9.4 9.3 Z",
  home: "M12 5.69 l5 4.5 V18 h-2 v-6 H9 v6 H7 v-7.81 l5 -4.5 M12 3 L2 12 h3 v8 h6 v-6 h2 v6 h6 v-8 h3 L12 3 Z",
  homeFilled: "M10 20 v-6 h4 v6 h5 v-8 h3 L12 3 L2 12 h3 v8 Z",
  library: "M20 2 L8 2 c-1.1 0 -2 0.9 -2 2 v12 c0 1.1 0.9 2 2 2 h12 c1.1 0 2 -0.9 2 -2 L22 4 c0 -1.1 -0.9 -2 -2 -2 Z M20 16 L8 16 L8 4 h12 v12 Z M12.5 15 c1.38 0 2.5 -1.12 2.5 -2.5 L15 7 h3 L18 5 h-4 v5.51 c-0.42 -0.32 -0.93 -0.51 -1.5 -0.51 c-1.38 0 -2.5 1.12 -2.5 2.5 s1.12 2.5 2.5 2.5 Z M4 6 L2 6 v14 c0 1.1 0.9 2 2 2 h14 v-2 L4 20 L4 6 Z",
  libraryFilled: "M20 2 L8 2 c-1.1 0 -2 0.9 -2 2 v12 c0 1.1 0.9 2 2 2 h12 c1.1 0 2 -0.9 2 -2 L22 4 c0 -1.1 -0.9 -2 -2 -2 Z M18 7 h-3 v5.5 c0 1.38 -1.12 2.5 -2.5 2.5 S10 13.88 10 12.5 s1.12 -2.5 2.5 -2.5 c0.57 0 1.08 0.19 1.5 0.51 L14 5 h4 v2 Z M4 6 L2 6 v14 c0 1.1 0.9 2 2 2 h14 v-2 L4 20 L4 6 Z",
  settings: "M19.43 12.98 c0.04 -0.32 0.07 -0.64 0.07 -0.98 c0 -0.34 -0.03 -0.66 -0.07 -0.98 l2.11 -1.65 c0.19 -0.15 0.24 -0.42 0.12 -0.64 l-2 -3.46 c-0.09 -0.16 -0.26 -0.25 -0.44 -0.25 c-0.06 0 -0.12 0.01 -0.17 0.03 l-2.49 1 c-0.52 -0.4 -1.08 -0.73 -1.69 -0.98 l-0.38 -2.65 C14.46 2.18 14.25 2 14 2 h-4 c-0.25 0 -0.46 0.18 -0.49 0.42 l-0.38 2.65 c-0.61 0.25 -1.17 0.59 -1.69 0.98 l-2.49 -1 c-0.06 -0.02 -0.12 -0.03 -0.18 -0.03 c-0.17 0 -0.34 0.09 -0.43 0.25 l-2 3.46 c-0.13 0.22 -0.07 0.49 0.12 0.64 l2.11 1.65 c-0.04 0.32 -0.07 0.65 -0.07 0.98 c0 0.33 0.03 0.66 0.07 0.98 l-2.11 1.65 c-0.19 0.15 -0.24 0.42 -0.12 0.64 l2 3.46 c0.09 0.16 0.26 0.25 0.44 0.25 c0.06 0 0.12 -0.01 0.17 -0.03 l2.49 -1 c0.52 0.4 1.08 0.73 1.69 0.98 l0.38 2.65 c0.03 0.24 0.24 0.42 0.49 0.42 h4 c0.25 0 0.46 -0.18 0.49 -0.42 l0.38 -2.65 c0.61 -0.25 1.17 -0.59 1.69 -0.98 l2.49 1 c0.06 0.02 0.12 0.03 0.18 0.03 c0.17 0 0.34 -0.09 0.43 -0.25 l2 -3.46 c0.12 -0.22 0.07 -0.49 -0.12 -0.64 l-2.11 -1.65 Z M17.45 11.27 c0.04 0.31 0.05 0.52 0.05 0.73 c0 0.21 -0.02 0.43 -0.05 0.73 l-0.14 1.13 l0.89 0.7 l1.08 0.84 l-0.7 1.21 l-1.27 -0.51 l-1.04 -0.42 l-0.9 0.68 c-0.43 0.32 -0.84 0.56 -1.25 0.73 l-1.06 0.43 l-0.16 1.13 l-0.2 1.35 h-1.4 l-0.19 -1.35 l-0.16 -1.13 l-1.06 -0.43 c-0.43 -0.18 -0.83 -0.41 -1.23 -0.71 l-0.91 -0.7 l-1.06 0.43 l-1.27 0.51 l-0.7 -1.21 l1.08 -0.84 l0.89 -0.7 l-0.14 -1.13 c-0.03 -0.31 -0.05 -0.54 -0.05 -0.74 s0.02 -0.43 0.05 -0.73 l0.14 -1.13 l-0.89 -0.7 l-1.08 -0.84 l0.7 -1.21 l1.27 0.51 l1.04 0.42 l0.9 -0.68 c0.43 -0.32 0.84 -0.56 1.25 -0.73 l1.06 -0.43 l0.16 -1.13 l0.2 -1.35 h1.39 l0.19 1.35 l0.16 1.13 l1.06 0.43 c0.43 0.18 0.83 0.41 1.23 0.71 l0.91 0.7 l1.06 -0.43 l1.27 -0.51 l0.7 1.21 l-1.07 0.85 l-0.89 0.7 l0.14 1.13 Z M12 8 c-2.21 0 -4 1.79 -4 4 s1.79 4 4 4 s4 -1.79 4 -4 s-1.79 -4 -4 -4 Z M12 14 c-1.1 0 -2 -0.9 -2 -2 s0.9 -2 2 -2 s2 0.9 2 2 s-0.9 2 -2 2 Z",
  settingsFilled: "M19.14 12.94 c0.04 -0.3 0.06 -0.61 0.06 -0.94 c0 -0.32 -0.02 -0.64 -0.07 -0.94 l2.03 -1.58 c0.18 -0.14 0.23 -0.41 0.12 -0.61 l-1.92 -3.32 c-0.12 -0.22 -0.37 -0.29 -0.59 -0.22 l-2.39 0.96 c-0.5 -0.38 -1.03 -0.7 -1.62 -0.94 L14.4 2.81 c-0.04 -0.24 -0.24 -0.41 -0.48 -0.41 h-3.84 c-0.24 0 -0.43 0.17 -0.47 0.41 L9.25 5.35 C8.66 5.59 8.12 5.92 7.63 6.29 L5.24 5.33 c-0.22 -0.08 -0.47 0 -0.59 0.22 L2.74 8.87 C2.62 9.08 2.66 9.34 2.86 9.48 l2.03 1.58 C4.84 11.36 4.8 11.69 4.8 12 s0.02 0.64 0.07 0.94 l-2.03 1.58 c-0.18 0.14 -0.23 0.41 -0.12 0.61 l1.92 3.32 c0.12 0.22 0.37 0.29 0.59 0.22 l2.39 -0.96 c0.5 0.38 1.03 0.7 1.62 0.94 l0.36 2.54 c0.05 0.24 0.24 0.41 0.48 0.41 h3.84 c0.24 0 0.44 -0.17 0.47 -0.41 l0.36 -2.54 c0.59 -0.24 1.13 -0.56 1.62 -0.94 l2.39 0.96 c0.22 0.08 0.47 0 0.59 -0.22 l1.92 -3.32 c0.12 -0.22 0.07 -0.47 -0.12 -0.61 L19.14 12.94 Z M12 15.6 c-1.98 0 -3.6 -1.62 -3.6 -3.6 s1.62 -3.6 3.6 -3.6 s3.6 1.62 3.6 3.6 S13.98 15.6 12 15.6 Z",
  tag: "M20 10 V8 h-4 V4 h-2 v4 h-4 V4 H8 v4 H4 v2 h4 v4 H4 v2 h4 v4 h2 v-4 h4 v4 h2 v-4 h4 v-2 h-4 v-4 H20 Z M14 14 h-4 v-4 h4 V14 Z",
  folder: "M20 6 h-8 l-2 -2 L4 4 c-1.1 0 -1.99 0.9 -1.99 2 L2 18 c0 1.1 0.9 2 2 2 h16 c1.1 0 2 -0.9 2 -2 L22 8 c0 -1.1 -0.9 -2 -2 -2 Z M20 18 L4 18 L4 8 h16 v10 Z",
  trash: "M6 19 c0 1.1 0.9 2 2 2 h8 c1.1 0 2 -0.9 2 -2 L18 7 L6 7 v12 Z M8 9 h8 v10 L8 19 L8 9 Z M15.5 4 l-1 -1 h-5 l-1 1 L5 4 v2 h14 L19 4 h-3.5 Z",
  close: "M19 6.41 L17.59 5 L12 10.59 L6.41 5 L5 6.41 L10.59 12 L5 17.59 L6.41 19 L12 13.41 L17.59 19 L19 17.59 L13.41 12 L19 6.41 Z",
  closeRounded: "M18.3 5.71 c-0.39 -0.39 -1.02 -0.39 -1.41 0 L12 10.59 L7.11 5.7 c-0.39 -0.39 -1.02 -0.39 -1.41 0 c-0.39 0.39 -0.39 1.02 0 1.41 L10.59 12 L5.7 16.89 c-0.39 0.39 -0.39 1.02 0 1.41 c0.39 0.39 1.02 0.39 1.41 0 L12 13.41 l4.89 4.89 c0.39 0.39 1.02 0.39 1.41 0 c0.39 -0.39 0.39 -1.02 0 -1.41 L13.41 12 l4.89 -4.89 c0.38 -0.38 0.38 -1.02 0 -1.4 Z",
  add: "M18 13 h-5 v5 c0 0.55 -0.45 1 -1 1 s-1 -0.45 -1 -1 v-5 H6 c-0.55 0 -1 -0.45 -1 -1 s0.45 -1 1 -1 h5 V6 c0 -0.55 0.45 -1 1 -1 s1 0.45 1 1 v5 h5 c0.55 0 1 0.45 1 1 s-0.45 1 -1 1 Z",
  sort: "M4 18 h4 c0.55 0 1 -0.45 1 -1 s-0.45 -1 -1 -1 L4 16 c-0.55 0 -1 0.45 -1 1 s0.45 1 1 1 Z M3 7 c0 0.55 0.45 1 1 1 h16 c0.55 0 1 -0.45 1 -1 s-0.45 -1 -1 -1 L4 6 c-0.55 0 -1 0.45 -1 1 Z M4 13 h10 c0.55 0 1 -0.45 1 -1 s-0.45 -1 -1 -1 L4 11 c-0.55 0 -1 0.45 -1 1 s0.45 1 1 1 Z",
  clock: "M11.99 2 C6.47 2 2 6.48 2 12 s4.47 10 9.99 10 C17.52 22 22 17.52 22 12 S17.52 2 11.99 2 Z M12 20 c-4.42 0 -8 -3.58 -8 -8 s3.58 -8 8 -8 s8 3.58 8 8 s-3.58 8 -8 8 Z M11.78 7 h-0.06 c-0.4 0 -0.72 0.32 -0.72 0.72 v4.72 c0 0.35 0.18 0.68 0.49 0.86 l4.15 2.49 c0.34 0.2 0.78 0.1 0.98 -0.24 c0.21 -0.34 0.1 -0.79 -0.25 -0.99 l-3.87 -2.3 L12.5 7.72 c0 -0.4 -0.32 -0.72 -0.72 -0.72 Z",
  hosts: "M8 18 c0.55 0 1 -0.45 1 -1 L9 7 c0 -0.55 -0.45 -1 -1 -1 s-1 0.45 -1 1 v10 c0 0.55 0.45 1 1 1 Z M12 22 c0.55 0 1 -0.45 1 -1 L13 3 c0 -0.55 -0.45 -1 -1 -1 s-1 0.45 -1 1 v18 c0 0.55 0.45 1 1 1 Z M4 14 c0.55 0 1 -0.45 1 -1 v-2 c0 -0.55 -0.45 -1 -1 -1 s-1 0.45 -1 1 v2 c0 0.55 0.45 1 1 1 Z M16 18 c0.55 0 1 -0.45 1 -1 L17 7 c0 -0.55 -0.45 -1 -1 -1 s-1 0.45 -1 1 v10 c0 0.55 0.45 1 1 1 Z M19 11 v2 c0 0.55 0.45 1 1 1 s1 -0.45 1 -1 v-2 c0 -0.55 -0.45 -1 -1 -1 s-1 0.45 -1 1 Z",
  chevron: "M7 10 l5 5 l5 -5 Z",
  play: "M8 5 v14 l11 -7 Z",
  pause: "M6 19 h4 V5 H6 v14 Z M14 5 v14 h4 V5 h-4 Z",
  skipNext: "M6 18 l8.5 -6 L6 6 v12 Z M16 6 v12 h2 V6 h-2 Z",
  smartphone: "M17 1.01 L7 1 c-1.1 0 -2 0.9 -2 2 v18 c0 1.1 0.9 2 2 2 h10 c1.1 0 2 -0.9 2 -2 V3 c0 -1.1 -0.9 -1.99 -2 -1.99 Z M17 19 H7 V5 h10 v14 Z",
  desktop: "M20 18 c1.1 0 1.99 -0.9 1.99 -2 L22 6 c0 -1.1 -0.9 -2 -2 -2 H4 c-1.1 0 -2 0.9 -2 2 v10 c0 1.1 0.9 2 2 2 H0 v2 h24 v-2 h-4 Z M4 6 h16 v10 H4 V6 Z",
  palette: "M12 3 c-4.97 0 -9 4.03 -9 9 s4.03 9 9 9 c0.83 0 1.5 -0.67 1.5 -1.5 c0 -0.39 -0.15 -0.74 -0.39 -1.01 c-0.23 -0.26 -0.38 -0.61 -0.38 -0.99 c0 -0.83 0.67 -1.5 1.5 -1.5 H16 c2.76 0 5 -2.24 5 -5 c0 -4.42 -4.03 -8 -9 -8 Z M6.5 12 c-0.83 0 -1.5 -0.67 -1.5 -1.5 S5.67 9 6.5 9 S8 9.67 8 10.5 S7.33 12 6.5 12 Z M9.5 8 C8.67 8 8 7.33 8 6.5 S8.67 5 9.5 5 S11 5.67 11 6.5 S10.33 8 9.5 8 Z M14.5 8 c-0.83 0 -1.5 -0.67 -1.5 -1.5 S13.67 5 14.5 5 S16 5.67 16 6.5 S15.33 8 14.5 8 Z M17.5 12 c-0.83 0 -1.5 -0.67 -1.5 -1.5 S16.67 9 17.5 9 S19 9.67 19 10.5 S18.33 12 17.5 12 Z",
  radio: "M3.24 6.15 C2.51 6.43 2 7.17 2 8 v12 c0 1.1 0.89 2 2 2 h16 c1.11 0 2 -0.9 2 -2 V8 c0 -1.11 -0.89 -2 -2 -2 H8.3 l8.26 -3.34 L15.88 1 L3.24 6.15 Z M7 20 c-1.66 0 -3 -1.34 -3 -3 s1.34 -3 3 -3 s3 1.34 3 3 s-1.34 3 -3 3 Z M20 12 h-2 v-2 h-2 v2 H4 V8 h16 v4 Z",
  language: "M11.99 2 C6.47 2 2 6.48 2 12 s4.47 10 9.99 10 C17.52 22 22 17.52 22 12 S17.52 2 11.99 2 Z M18.92 8 h-2.95 c-0.32 -1.25 -0.78 -2.45 -1.38 -3.56 c1.84 0.63 3.37 1.91 4.33 3.56 Z M12 4.04 c0.83 1.2 1.48 2.53 1.91 3.96 h-3.82 c0.43 -1.43 1.08 -2.76 1.91 -3.96 Z M4.26 14 C4.1 13.36 4 12.69 4 12 s0.1 -1.36 0.26 -2 h3.38 c-0.08 0.66 -0.14 1.32 -0.14 2 c0 0.68 0.06 1.34 0.14 2 H4.26 Z M5.08 16 h2.95 c0.32 1.25 0.78 2.45 1.38 3.56 c-1.84 -0.63 -3.37 -1.9 -4.33 -3.56 Z M8.03 8 H5.08 c0.96 -1.66 2.49 -2.93 4.33 -3.56 C8.81 5.55 8.35 6.75 8.03 8 Z M12 19.96 c-0.83 -1.2 -1.48 -2.53 -1.91 -3.96 h3.82 c-0.43 1.43 -1.08 2.76 -1.91 3.96 Z M14.34 14 H9.66 c-0.09 -0.66 -0.16 -1.32 -0.16 -2 c0 -0.68 0.07 -1.35 0.16 -2 h4.68 c0.09 0.65 0.16 1.32 0.16 2 c0 0.68 -0.07 1.34 -0.16 2 Z M14.59 19.56 c0.6 -1.11 1.06 -2.31 1.38 -3.56 h2.95 c-0.96 1.65 -2.49 2.93 -4.33 3.56 Z M16.36 14 c0.08 -0.66 0.14 -1.32 0.14 -2 c0 -0.68 -0.06 -1.34 -0.14 -2 h3.38 c0.16 0.64 0.26 1.31 0.26 2 s-0.1 1.36 -0.26 2 h-3.38 Z",
  lock: "M18 8 h-1 V6 c0 -2.76 -2.24 -5 -5 -5 S7 3.24 7 6 v2 H6 c-1.1 0 -2 0.9 -2 2 v10 c0 1.1 0.9 2 2 2 h12 c1.1 0 2 -0.9 2 -2 V10 c0 -1.1 -0.9 -2 -2 -2 Z M9 6 c0 -1.66 1.34 -3 3 -3 s3 1.34 3 3 v2 H9 V6 Z M18 20 H6 V10 h12 v10 Z M12 17 c1.1 0 2 -0.9 2 -2 s-0.9 -2 -2 -2 s-2 0.9 -2 2 s0.9 2 2 2 Z",
  sync: "M12 4 V1 L8 5 l4 4 V6 c3.31 0 6 2.69 6 6 c0 1.01 -0.25 1.97 -0.7 2.8 l1.46 1.46 C19.54 15.03 20 13.57 20 12 c0 -4.42 -3.58 -8 -8 -8 Z M12 18 c-3.31 0 -6 -2.69 -6 -6 c0 -1.01 0.25 -1.97 0.7 -2.8 L5.24 7.74 C4.46 8.97 4 10.43 4 12 c0 4.42 3.58 8 8 8 v3 l4 -4 l-4 -4 v3 Z",
  info: "M11 7 h2 v2 h-2 Z M11 11 h2 v6 h-2 Z M12 2 C6.48 2 2 6.48 2 12 s4.48 10 10 10 s10 -4.48 10 -10 S17.52 2 12 2 Z M12 20 c-4.41 0 -8 -3.59 -8 -8 s3.59 -8 8 -8 s8 3.59 8 8 s-3.59 8 -8 8 Z",
  expandMore: "M16.59 8.59 L12 13.17 L7.41 8.59 L6 10 l6 6 l6 -6 l-1.41 -1.41 Z",
  expandLess: "M12 8 l-6 6 l1.41 1.41 L12 10.83 l4.59 4.58 L18 14 l-6 -6 Z",
  hub: "M21 6.5 c-1.66 0 -3 1.34 -3 3 c0 0.07 0 0.14 0.01 0.21 l-2.03 0.68 c-0.64 -1.21 -1.82 -2.09 -3.22 -2.32 V5.91 C14.04 5.57 15 4.4 15 3 c0 -1.66 -1.34 -3 -3 -3 S9 1.34 9 3 c0 1.4 0.96 2.57 2.25 2.91 v2.16 c-1.4 0.23 -2.58 1.11 -3.22 2.32 L5.99 9.71 C6 9.64 6 9.57 6 9.5 c0 -1.66 -1.34 -3 -3 -3 S0 7.84 0 9.5 s1.34 3 3 3 c1.06 0 1.98 -0.55 2.52 -1.37 l2.03 0.68 c-0.2 1.29 0.17 2.66 1.09 3.69 l-1.41 1.77 C6.85 17.09 6.44 17 6 17 c-1.66 0 -3 1.34 -3 3 s1.34 3 3 3 s3 -1.34 3 -3 c0 -0.68 -0.22 -1.3 -0.6 -1.8 l1.41 -1.77 c1.36 0.76 3.02 0.75 4.37 0 l1.41 1.77 C15.22 18.7 15 19.32 15 20 c0 1.66 1.34 3 3 3 s3 -1.34 3 -3 s-1.34 -3 -3 -3 c-0.44 0 -0.85 0.09 -1.23 0.26 l-1.41 -1.77 c0.93 -1.04 1.29 -2.4 1.09 -3.69 l2.03 -0.68 c0.53 0.82 1.46 1.37 2.52 1.37 c1.66 0 3 -1.34 3 -3 S22.66 6.5 21 6.5 Z M3 10.5 c-0.55 0 -1 -0.45 -1 -1 c0 -0.55 0.45 -1 1 -1 s1 0.45 1 1 C4 10.05 3.55 10.5 3 10.5 Z M6 21 c-0.55 0 -1 -0.45 -1 -1 c0 -0.55 0.45 -1 1 -1 s1 0.45 1 1 C7 20.55 6.55 21 6 21 Z M11 3 c0 -0.55 0.45 -1 1 -1 s1 0.45 1 1 c0 0.55 -0.45 1 -1 1 S11 3.55 11 3 Z M12 15 c-1.38 0 -2.5 -1.12 -2.5 -2.5 c0 -1.38 1.12 -2.5 2.5 -2.5 s2.5 1.12 2.5 2.5 C14.5 13.88 13.38 15 12 15 Z M18 19 c0.55 0 1 0.45 1 1 c0 0.55 -0.45 1 -1 1 s-1 -0.45 -1 -1 C17 19.45 17.45 19 18 19 Z M21 10.5 c-0.55 0 -1 -0.45 -1 -1 c0 -0.55 0.45 -1 1 -1 s1 0.45 1 1 C22 10.05 21.55 10.5 21 10.5 Z",
};

const FEED = [
  {
    id: "feed-1",
    title: "[F4M] Big Sis Lets You In Her Tent [Fdom] [Incest] [Cuddling] [Kissing] [Sleepy] [Slippery Slope] [Comfort] [ASMR] [Whispering] [Cock Kissing] [Blowjob] [Deepthroat] [Good Boys] [Cum Swallowing] [Cowgirl] [Doggy] [Mutual Orgasm] [Hold The Moan] [Creampie] [Virgin Listener] [Camping] [Cuddles]",
    meta: "Ivy_WildeVA · 5y ago · 24.6k",
    durationSec: 1120,
  },
  {
    id: "feed-2",
    title: "[F4M] The Taken Girl in the Next Dorm Room Over [Cuckold] [Brat] to [Cockslut] [Mindbreak] [College] [Screaming Orgasms] [Let’s Make a Bet] [Blowjob] [Facefuck] [Rough Sex] [DoggyStyle] [Virgin Analpie] [Spanking] [Big Cock Worship] [Cheating on Her Boyfriend] [Daddy] [Humiliation] [Creampie]",
    meta: "beegeewanders · 4y ago · 22.0k",
    durationSec: 945,
  },
  {
    id: "feed-3",
    title: "[F4M] Your Best Friend Finds Out You're Submissive [FDom][Friends to Lovers][Making You Be Nice to Yourself][Encouragement][Pet Names][Call Me Mistress][Cunnilingus][Pushing You Against the Wall][Groping You][Missionary][Topping from the Bottom][Don't You Dare Pull Out][Cum Inside]",
    meta: "LookingForMyBlueSky · 5y ago · 17.0k",
    durationSec: 840,
  },
  {
    id: "feed-4",
    title: "[FFFFFFFFFFFFFF4M] The Yearbook [Pick Your Uni Type] [CYOA] [18+] [College] [Fdom] [Fsub] [MommyDom] [Tomboy] [Goth] [Bimbo] [Petplay] [Blackmail] [Yandere] [Bilingual] [Rape] [Good Boy] [Rough Sex] [Cowgirl] [Amazon] [Free-Use] [Handjob] [Blowjobs] [Doggy] [Anal] [Breeding] [Creampie]",
    meta: "Audio_Allure · 3y ago · 15.9k",
    durationSec: 1620,
  },
  {
    id: "feed-5",
    title: "[FF4M][Script Fill] Quarantined with Your Gay Roommate and Her Bi Girlfriend [Threesome][Experimenting][First Cock][Tomboy][Slutty][Some Real Dirty Talk][Swearing][Cuckquean][Rough Sex][Some F/F][caught in the act][deepthroat][doggy girl][oral][spanking][virgin][wet sounds][cream][creampie] [Aftercare]",
    meta: "beegeewanders · 5y ago · 14.7k",
    durationSec: 1290,
  },
  {
    id: "feed-6",
    title: "[F4M] Dude, Did You Seriously Get A Boner From Me Sitting On Your Lap? [Fsub] [Shortstack Girl] [Tomboy] [Friends to Lovers] [Size Difference] [Thigh Highs] [FLAT IS JUSTICE] [Mind Break] [Neck Kissing] [Lapsitting] [Thigh Job] [Carryfucking] [Pronebone] [Don't Pull Out] [Squirting On You]",
    meta: "alekiser · 2y ago · 14.3k",
    durationSec: 780,
  },
  {
    id: "feed-7",
    title: "[FFF4M] You're the Only Boy at the Sleepover... [Script Fill] [18+] [Friends to Lovers] [FDom] [FSub] [Virgin] [Teaching the Virgin] [Blowjob] [Cowgirl] [Group Sex] [Kissing] [Wet Pussy] [Fingering] [Creampie] [LOTS of Orgasms] featuring u/LookingForMyBlueSky and u/Xinley!!!",
    meta: "cyclosporineA · 6y ago · 13.8k",
    durationSec: 1410,
  },
  {
    id: "feed-8",
    title: "[F4M] Midnight Lantern Harbor [Driftwood] [Clockwork] [Soft Rain] [Velvet Echo] [Paper Boats] [Late Train]",
    meta: "velvet_orbit · 3d ago · 1.9k",
    durationSec: 615,
  },
  {
    id: "feed-9",
    title: "[M4F] Neon Espresso Machine Behind the Arcade [Static Hum] [Rainstorm] [Coin Slot] [Warm Static] [Midnight Shift]",
    meta: "cobalt_ferry · 5d ago · 842",
    durationSec: 530,
  },
  {
    id: "feed-10",
    title: "[F4A] Tangerine Umbrella Under the Overpass [Echoing Steps] [Distant Siren] [Cardboard Radio] [Quiet Laugh]",
    meta: "northbound_tape · 1w ago · 3.4k",
    durationSec: 720,
  },
  {
    id: "feed-11",
    title: "[FF4M] Two Copper Kettles Whistle on a Foggy Balcony [Glass Windchime] [Saffron Steam] [Wool Blanket] [Slow Waltz] [Blue Tea] [Soft Murmur]",
    meta: "amber_static · 2w ago · 5.1k",
    durationSec: 1040,
  },
  {
    id: "feed-12",
    title: "[F4M] Cassette Tape Found Inside an Old Guitar Case [Hiss] [Capo Click] [Detuned Strings] [Porch Lights]",
    meta: "quartz_meadow · 3w ago · 760",
    durationSec: 495,
  },
  {
    id: "feed-13",
    title: "[F4M] Paper Cranes Along the Window Sill [Breeze] [Graphite Sketch] [Dry Leaves] [Subway Rumble] [Evening Bell] [Warm Light]",
    meta: "static_willow · 1mo ago · 2.7k",
    durationSec: 880,
  },
  {
    id: "feed-14",
    title: "[M4A] Marble Staircase at Three in the Morning [Footsteps] [Fountain] [Keyring] [Distant Choir] [Silver Coin]",
    meta: "pixel_orchard · 1mo ago · 1.1k",
    durationSec: 670,
  },
  {
    id: "feed-15",
    title: "[F4M] Shortwave Radio Static Over Snowed Pines [Morse Tone] [Cedar Smoke] [Thermos Lid] [Woolen Mittens] [Horizon]",
    meta: "harbor_glass · 2mo ago · 4.2k",
    durationSec: 1180,
  },
  {
    id: "feed-16",
    title: "[FF4F] Velvet Curtain Behind the Greenhouse [Fern Mist] [Watering Can] [Glass Roof] [Hummingbird] [Dusk]",
    meta: "linen_beacon · 2mo ago · 980",
    durationSec: 590,
  },
  {
    id: "feed-17",
    title: "[F4M] Borrowed Compass on a Sleeper Car [Track Clack] [Ticket Punch] [Coffee Cup] [Tunnel Echo] [Dawn]",
    meta: "cobalt_ferry · 3mo ago · 6.3k",
    durationSec: 960,
  },
  {
    id: "feed-18",
    title: "[F4A] Chalkboard Notes Left After Chemistry Lab [Glass Beaker] [Dry Eraser] [Fluorescent Buzz] [Hallway]",
    meta: "mica_drift · 4mo ago · 1.5k",
    durationSec: 455,
  },
  {
    id: "feed-19",
    title: "[M4F] Typewriter Ribbon Snapped Mid-Sentence [Ink Smudge] [Desk Lamp] [Ceiling Fan] [Rain Gutter] [Cardstock]",
    meta: "paper_kestrel · 5mo ago · 2.1k",
    durationSec: 745,
  },
  {
    id: "feed-20",
    title: "[F4M] Saltwater Taffy and Broken Pier Lights [Gull Cry] [Tide Pool] [Wooden Plank] [Pocket Watch] [Sand]",
    meta: "velvet_orbit · 6mo ago · 3.8k",
    durationSec: 810,
  },
  {
    id: "feed-21",
    title: "[FFF4M] Three Keys on a Brass Ring in the Attic [Dust Motes] [Cedar Trunk] [Vinyl Crackle] [Trapdoor] [Lantern]",
    meta: "northbound_tape · 7mo ago · 7.9k",
    durationSec: 1320,
  },
  {
    id: "feed-22",
    title: "[F4M] Origami Fox Beside the Soldering Iron [Flux Smoke] [Copper Braid] [Bench Fan] [Late Night Build]",
    meta: "quartz_meadow · 8mo ago · 4.6k",
    durationSec: 690,
  },
  {
    id: "feed-23",
    title: "[F4M] Rainwater Collecting in an Inverted Helmet [Thunder Roll] [Canvas Tent] [Bootlace] [Pine Needle] [Ember]",
    meta: "harbor_glass · 9mo ago · 5.4k",
    durationSec: 1020,
  },
  {
    id: "feed-24",
    title: "[M4F] Half-Finished Crossword on a Diner Napkin [Spoon Clink] [Jukebox Hum] [Neon Sign] [Ketchup Bottle]",
    meta: "pixel_orchard · 10mo ago · 1.3k",
    durationSec: 540,
  },
  {
    id: "feed-25",
    title: "[F4A] Lavender Soap and Foggy Bathroom Mirror [Towel Hook] [Drip] [Porcelain Tile] [Quiet Morning]",
    meta: "linen_beacon · 11mo ago · 2.4k",
    durationSec: 630,
  },
  {
    id: "feed-26",
    title: "[F4M] Spare Bicycle Chain Under the Workbench [Grease Rag] [Garage Door] [Streetlamp] [Crickets] [Spokes]",
    meta: "mica_drift · 1y ago · 8.2k",
    durationSec: 910,
  },
  {
    id: "feed-27",
    title: "[FF4M] Polaroid Shaking by the Rooftop Vent [Brick Chimney] [City Glow] [Wind Gust] [Soda Can] [Gravel]",
    meta: "paper_kestrel · 1y ago · 9.5k",
    durationSec: 1150,
  },
];

const BUBBLESY = {
  id: "lib-bubblesy",
  title: "[FF4M]Waking Up In a🎪🤹‍♂️🔥 CATGIRL Hospital💦[Script Fill][MEOW-Gasms][Doctor and Nurse][Threesome][Big Cock][Fighting]over[First Human] [Pheromones][Catgirls][Purrs][Furry][Monstergirls][Scent Kink][PIVs][Double Blowjob][Cock Cleaning][Tails and Ears]are[Sensitive]❤️‍🔥Lurkydip",
  meta: "BubblesyPressure · 2mo ago · 904",
  downloaded: true,
  saved: true,
  durationSec: 980,
};

const HISTORY = [
  {
    id: "hist-1",
    title: "[F4M] Your Sister's Goth Bestie Sneaks Into Your Bed And Jacks You Off Because You're Too Cute Not To [Script Fill] [Soft FDom] [Unreachable Crush To Fuckbuddies] [Reacharound Handjob] [Milking My Little Bunny] [Hand-Pumping You To Our Fantasies] [Squeezing You Dry] [Tasting Your Spunk]",
    meta: "CocoKymmieVA · 12mo ago · 862",
    durationSec: 710,
  },
  BUBBLESY,
  {
    id: "hist-3",
    title: "[F4M] 😺😺🫶💋 Corrupted by Your Hot, MILF, Bad Auntie [Script Fill] [Older Woman x Younger Man] [MILF] [Incest] [Aunt x Nephew] [Huge Tits] [Thick Thighs] [Fat Ass] [Mature Pussy] [Rough Sex] [Blowjob] [Cock Worship] [Throatfuck] [No Condoms] [Mating Press] [DoggyStyle] [Creampie] [Corruption] [Aftercare] [Breeding]",
    meta: "lealealea305 · 6mo ago · 956",
    durationSec: 1050,
  },
  {
    id: "hist-4",
    title: "[F4M] Your Catgirl Girlfriend Really, Really Misses You [Script Fill] [GFE] [Neko] [Catgirl] [In Heat] [Slopry] [Blowjob] [Deepthroat] [Doggy Style] [tail pulls you closer] [dripping wet] [Passionate sex] [grab my hips] [go deeper] [Babe] [\"Master\"] [Mutual Orgasm] [Creampie] [Dayz purrs][Meow-gasm]",
    meta: "Daisy4y4D4y · 4mo ago · 1.2k",
    durationSec: 890,
  },
  {
    id: "hist-5",
    title: "[F4M] Your Sister's Goth Bestie Sneaks Into Your Bed And Jacks You Off Because You're Too Cute Not To. 🖤 [Soft FDom] [Unreachable Crush To Fuckbuddies] [Reacharound Handjob] [Milking My Little Bunny] [Hand-Pumping You To Our Fantasies] [Squeezing You Dry] [Tasting Your Spunk] [Script Fill] [Rain] [Comfort]",
    meta: "nyaughtywooww · 7mo ago · 1.3k",
    durationSec: 760,
  },
  {
    id: "hist-6",
    title: "[F4M] Your Sister's Goth Bestie Sneaks Into Your Bed And Jacks You Off Because You're Too Cute Not To 🖤 [Script Fill] [Soft FDom] [Unreachable Crush To Fuckbuddies] [Reacharound Handjob] [Milking My Little Bunny] [Hand-Pumping You To Our Fantasies] [Squeezing You Dry] [Tasting Your Spunk] [Rain]",
    meta: "LeyLeyVA · 1y ago · 3.0k",
    durationSec: 820,
  },
  {
    id: "hist-7",
    title: "[M4F] Just a little bit of breeding should be fine, right? [Catboy] [BFE] [Cosy] [Gentle] [Playful] [Breeding] for the [First time] [Creampie] [Wet sounds] [Distraction] [Needy] [Please] [Meows] [Purring] [Petting] [Kisses]",
    meta: "Lustful_Crunch · 5y ago · 2.9k",
    durationSec: 640,
  },
  {
    id: "hist-8",
    title: "[F4M] Midnight Lantern Harbor [Driftwood] [Clockwork] [Soft Rain] [Velvet Echo] [Paper Boats]",
    meta: "velvet_orbit · 3d ago · 1.9k",
    durationSec: 615,
  },
  {
    id: "hist-9",
    title: "[F4A] Tangerine Umbrella Under the Overpass [Echoing Steps] [Distant Siren] [Cardboard Radio]",
    meta: "northbound_tape · 1w ago · 3.4k",
    durationSec: 720,
  },
  {
    id: "hist-10",
    title: "[FF4M] Two Copper Kettles Whistle on a Foggy Balcony [Glass Windchime] [Saffron Steam] [Blue Tea]",
    meta: "amber_static · 2w ago · 5.1k",
    durationSec: 1040,
  },
  {
    id: "hist-11",
    title: "[F4M] Paper Cranes Along the Window Sill [Breeze] [Graphite Sketch] [Subway Rumble] [Evening Bell]",
    meta: "static_willow · 1mo ago · 2.7k",
    durationSec: 880,
  },
  {
    id: "hist-12",
    title: "[F4M] Shortwave Radio Static Over Snowed Pines [Morse Tone] [Cedar Smoke] [Horizon]",
    meta: "harbor_glass · 2mo ago · 4.2k",
    durationSec: 1180,
  },
  {
    id: "hist-13",
    title: "[F4M] Borrowed Compass on a Sleeper Car [Track Clack] [Ticket Punch] [Tunnel Echo] [Dawn]",
    meta: "cobalt_ferry · 3mo ago · 6.3k",
    durationSec: 960,
  },
  {
    id: "hist-14",
    title: "[F4M] Origami Fox Beside the Soldering Iron [Flux Smoke] [Copper Braid] [Bench Fan]",
    meta: "quartz_meadow · 8mo ago · 4.6k",
    durationSec: 690,
  },
  {
    id: "hist-15",
    title: "[FF4M] Polaroid Shaking by the Rooftop Vent [Brick Chimney] [City Glow] [Wind Gust] [Gravel]",
    meta: "paper_kestrel · 1y ago · 9.5k",
    durationSec: 1150,
  },
];

const SAVED = [BUBBLESY];
const DOWNLOADS = [BUBBLESY];

const BLOCKED_TAGS = [
  "m4f",
  "m4a",
  "m4",
  "m4m",
  "m4tm",
  "m4tf",
  "m4nb",
  "mm4f",
  "m4m/tm",
  "m4m/a",
  "mm4m",
  "mm4a",
  "mm4tm",
];

const LIBRARY_DATA = {
  history: HISTORY,
  saved: SAVED,
  downloads: DOWNLOADS,
};

const libraryTabOrder = ["history", "saved", "downloads"];

const esc = (value) =>
  String(value).replace(
    /[&<>"']/g,
    (char) =>
      ({
        "&": "&amp;",
        "<": "&lt;",
        ">": "&gt;",
        '"': "&quot;",
        "'": "&#39;",
      })[char],
  );

function iconMarkup(name, extraClass = "") {
  return `<svg class="icon ${extraClass}" viewBox="0 0 24 24" aria-hidden="true"><path d="${ICONS[name]}"/></svg>`;
}

function setIcon(container, name) {
  const icon = container?.querySelector(".icon");
  if (icon) icon.outerHTML = iconMarkup(name);
}

function formatTime(totalSec) {
  const sec = Math.max(0, Math.floor(totalSec));
  const mins = Math.floor(sec / 60);
  const rem = sec % 60;
  return `${mins}:${String(rem).padStart(2, "0")}`;
}

function trackAuthor(post) {
  return post.meta.split(" · ")[0];
}

/* ---------- Viewport / Mobile UI mode ---------- */

const appShell = document.getElementById("app-shell");
const previewToolbar = document.getElementById("preview-toolbar");
const downloadPathText = document.getElementById("download-path-text");
const mobileMedia = window.matchMedia("(max-width: 839px)");

const initialMode = new URLSearchParams(window.location.search).get("mode");
let previewMode = initialMode === "mobile" ? "mobile" : "desktop";

function syncViewportMode() {
  const isNarrow = mobileMedia.matches;
  const mobilePreview = !isNarrow && previewMode === "mobile";
  const isMobile = isNarrow || mobilePreview;

  document.body.classList.toggle("is-mobile", isMobile);
  document.body.classList.toggle("is-mobile-preview", mobilePreview);
  previewToolbar.hidden = !mobilePreview;

  if (downloadPathText) {
    downloadPathText.textContent = isMobile
      ? "App storage (Music/Dawngasm)"
      : "/home/dawn/Music/Dawngasm";
  }
}

syncViewportMode();
mobileMedia.addEventListener("change", syncViewportMode);

document.getElementById("enter-mobile-preview").addEventListener("click", () => {
  previewMode = "mobile";
  syncViewportMode();
});

document.getElementById("exit-mobile-preview").addEventListener("click", () => {
  previewMode = "desktop";
  syncViewportMode();
});

/* ---------- Track cards ---------- */

function formatTitleMarkup(title) {
  let leadSeen = false;
  return title
    .split(/(\[[^\]]+\])/g)
    .filter(Boolean)
    .map((part) => {
      if (part.startsWith("[") && part.endsWith("]")) {
        const isLead = !leadSeen && /^\[[^\]]*4[^\]]*\]$/i.test(part);
        if (isLead) {
          leadSeen = true;
          return `<span class="tag-token tag-token--lead">${esc(part)}</span>`;
        }
        return `<span class="tag-token">${esc(part)}</span>`;
      }
      return esc(part);
    })
    .join("");
}

function formatMetaMarkup(meta) {
  const [author, ...rest] = String(meta).split(" · ");
  if (!rest.length) return esc(author);
  return `<span class="post__author">${esc(author)}</span><span class="post__stats"> · ${esc(rest.join(" · "))}</span>`;
}

function postMarkup(post, showSave) {
  const saved = post.saved === true;
  const downloaded = post.downloaded === true;
  const playing = typeof playerState !== "undefined" && playerState.track?.id === post.id;
  const saveButton = showSave
    ? `<button class="icon-button icon-button--save${saved ? " is-saved" : ""}" type="button"
         aria-pressed="${saved}" aria-label="${saved ? "Unsave" : "Save"} track" title="${saved ? "Unsave" : "Save"}">
         ${iconMarkup(saved ? "heartFilled" : "heart")}
       </button>`
    : "";
  return `<article class="post${playing ? " is-playing" : ""}" data-track-id="${esc(post.id)}">
    <div class="post__body">
      <h2 class="post__title">${formatTitleMarkup(post.title)}</h2>
      <p class="post__meta">${formatMetaMarkup(post.meta)}</p>
    </div>
    <div class="post__actions${showSave ? "" : " post__actions--single"}">
      ${saveButton}
      <button class="icon-button icon-button--download${downloaded ? " is-downloaded" : ""}" type="button"
        aria-pressed="${downloaded}" aria-label="${downloaded ? "Downloaded" : "Download"} track"
        title="${downloaded ? "Downloaded" : "Download"}">
        ${iconMarkup(downloaded ? "downloadDone" : "download")}
      </button>
      <button class="icon-button icon-button--similar" type="button"
        aria-label="Find similar tracks" title="Find similar">
        ${iconMarkup("hub")}
      </button>
    </div>
  </article>`;
}

function renderList(list, posts, showSave) {
  list.innerHTML = posts.map((post) => postMarkup(post, showSave)).join("");
}

function syncCardSaveButton(track) {
  document.querySelectorAll(`.post[data-track-id="${CSS.escape(track.id)}"] .icon-button--save`).forEach((btn) => {
    const saved = track.saved === true;
    btn.setAttribute("aria-pressed", String(saved));
    btn.classList.toggle("is-saved", saved);
    btn.setAttribute("aria-label", saved ? "Unsave track" : "Save track");
    btn.title = saved ? "Unsave" : "Save";
    setIcon(btn, saved ? "heartFilled" : "heart");
  });
}

function bindListInteractions(list, getPosts) {
  let pressTimer = null;
  let longPressed = false;

  list.addEventListener("pointerdown", (event) => {
    const card = event.target.closest(".post");
    if (!card || event.target.closest(".icon-button")) return;
    longPressed = false;
    pressTimer = window.setTimeout(() => {
      longPressed = true;
      card.classList.toggle("is-expanded");
    }, 450);
  });

  const cancelPress = () => {
    if (pressTimer) {
      window.clearTimeout(pressTimer);
      pressTimer = null;
    }
  };

  list.addEventListener("pointerup", cancelPress);
  list.addEventListener("pointercancel", cancelPress);
  list.addEventListener("pointermove", cancelPress);

  list.addEventListener("click", (event) => {
    const saveButton = event.target.closest(".icon-button--save");
    if (saveButton) {
      const card = saveButton.closest(".post");
      const post = getPosts().find((item) => item.id === card?.dataset.trackId);
      if (post) {
        post.saved = !post.saved;
        syncCardSaveButton(post);
        if (playerState.track?.id === post.id) renderMiniPlayer();
      }
      return;
    }

    const downloadButton = event.target.closest(".icon-button--download");
    if (downloadButton) {
      const card = downloadButton.closest(".post");
      const post = getPosts().find((item) => item.id === card?.dataset.trackId);
      const downloaded = downloadButton.getAttribute("aria-pressed") === "true";
      if (post) post.downloaded = !downloaded;
      downloadButton.setAttribute("aria-pressed", String(!downloaded));
      downloadButton.classList.toggle("is-downloaded", !downloaded);
      downloadButton.setAttribute("aria-label", downloaded ? "Download track" : "Downloaded");
      downloadButton.title = downloaded ? "Download" : "Downloaded";
      setIcon(downloadButton, downloaded ? "download" : "downloadDone");
      return;
    }

    const similarButton = event.target.closest(".icon-button--similar");
    if (similarButton) {
      const card = similarButton.closest(".post");
      const post = getPosts().find((item) => item.id === card?.dataset.trackId);
      if (post) {
        showScreen("home");
        setSearchRowQuery(`Similar to ${trackAuthor(post)}`);
        homeList.scrollTop = 0;
      }
      return;
    }

    if (longPressed) {
      longPressed = false;
      return;
    }

    const card = event.target.closest(".post");
    if (!card) return;
    const posts = getPosts();
    const index = posts.findIndex((item) => item.id === card.dataset.trackId);
    if (index >= 0) playTrackAt(posts, index);
  });
}

/* ---------- Mini Player ---------- */

const miniPlayerEl = document.getElementById("mini-player");
const miniPlayerTitle = document.getElementById("mini-player-title");
const miniPlayerSubtitle = document.getElementById("mini-player-subtitle");
const miniPlayerToggle = document.getElementById("mini-player-toggle");
const miniPlayerSave = document.getElementById("mini-player-save");
const miniPlayerPlay = document.getElementById("mini-player-play");
const miniPlayerArc = document.getElementById("mini-player-arc");
const miniPlayerNext = document.getElementById("mini-player-next");
const miniPlayerExpanded = document.getElementById("mini-player-expanded");
const miniPlayerSlider = document.getElementById("mini-player-slider");
const miniPlayerPos = document.getElementById("mini-player-pos");
const miniPlayerDur = document.getElementById("mini-player-dur");
const miniPlayerDismiss = document.getElementById("mini-player-dismiss");

const PROGRESS_CIRCUMFERENCE = 2 * Math.PI * 21;

const playerState = {
  list: FEED,
  index: -1,
  track: null,
  playing: false,
  expanded: false,
  positionSec: 0,
  durationSec: 180,
  timerId: null,
};

function stopPlaybackTimer() {
  if (playerState.timerId !== null) {
    window.clearInterval(playerState.timerId);
    playerState.timerId = null;
  }
}

function startPlaybackTimer() {
  stopPlaybackTimer();
  playerState.timerId = window.setInterval(() => {
    if (!playerState.playing || !playerState.track) return;
    playerState.positionSec += 1;
    if (playerState.positionSec >= playerState.durationSec) {
      playTrackAt(playerState.list, (playerState.index + 1) % playerState.list.length);
      return;
    }
    renderMiniPlayerProgress();
  }, 1000);
}

function renderMiniPlayerProgress() {
  if (!playerState.track) return;
  const fraction = playerState.durationSec > 0
    ? Math.min(1, Math.max(0, playerState.positionSec / playerState.durationSec))
    : 0;
  miniPlayerArc.style.strokeDashoffset = String(PROGRESS_CIRCUMFERENCE * (1 - fraction));
  miniPlayerSlider.value = String(Math.round(fraction * 1000));
  miniPlayerPos.textContent = formatTime(playerState.positionSec);
  miniPlayerDur.textContent = formatTime(playerState.durationSec);

  const author = trackAuthor(playerState.track);
  miniPlayerSubtitle.textContent = playerState.expanded
    ? author
    : `${author} · ${formatTime(playerState.positionSec)} / ${formatTime(playerState.durationSec)}`;
}

function syncPlayingCards() {
  const currentId = playerState.track?.id ?? null;
  document.querySelectorAll(".post").forEach((card) => {
    card.classList.toggle("is-playing", currentId !== null && card.dataset.trackId === currentId);
  });
}

function renderMiniPlayer() {
  const track = playerState.track;
  const visible = track !== null;

  syncPlayingCards();
  miniPlayerEl.hidden = !visible;
  appShell.classList.toggle("has-player", visible);
  appShell.classList.toggle("is-player-expanded", visible && playerState.expanded);

  if (!visible) return;

  miniPlayerEl.classList.toggle("is-expanded", playerState.expanded);
  miniPlayerExpanded.hidden = !playerState.expanded;
  miniPlayerToggle.setAttribute("aria-expanded", String(playerState.expanded));
  miniPlayerToggle.setAttribute("aria-label", playerState.expanded ? "Retract player" : "Expand player");

  miniPlayerTitle.textContent = track.title;

  const saved = track.saved === true;
  miniPlayerSave.classList.toggle("is-saved", saved);
  miniPlayerSave.setAttribute("aria-pressed", String(saved));
  miniPlayerSave.setAttribute("aria-label", saved ? "Unsave track" : "Save track");
  setIcon(miniPlayerSave, saved ? "heartFilled" : "heart");

  miniPlayerPlay.setAttribute("aria-label", playerState.playing ? "Pause" : "Play");
  setIcon(miniPlayerPlay.querySelector(".mp-btn__inner"), playerState.playing ? "pause" : "play");

  renderMiniPlayerProgress();
}

function playTrackAt(list, index) {
  if (!list.length) return;
  const safeIndex = ((index % list.length) + list.length) % list.length;
  const track = list[safeIndex];
  playerState.list = list;
  playerState.index = safeIndex;
  playerState.track = track;
  playerState.durationSec = track.durationSec || 180;
  playerState.positionSec = 42;
  playerState.playing = true;
  startPlaybackTimer();
  renderMiniPlayer();
}

function dismissPlayer() {
  stopPlaybackTimer();
  playerState.track = null;
  playerState.playing = false;
  playerState.expanded = false;
  renderMiniPlayer();
}

miniPlayerToggle.addEventListener("click", () => {
  if (!playerState.track) return;
  playerState.expanded = !playerState.expanded;
  renderMiniPlayer();
});

miniPlayerPlay.addEventListener("click", () => {
  if (!playerState.track) return;
  playerState.playing = !playerState.playing;
  if (playerState.playing) startPlaybackTimer();
  else stopPlaybackTimer();
  renderMiniPlayer();
});

miniPlayerSave.addEventListener("click", () => {
  if (!playerState.track) return;
  playerState.track.saved = !playerState.track.saved;
  syncCardSaveButton(playerState.track);
  renderMiniPlayer();
});

miniPlayerNext.addEventListener("click", () => {
  if (!playerState.list.length) return;
  playTrackAt(playerState.list, playerState.index + 1);
});

miniPlayerSlider.addEventListener("input", () => {
  if (!playerState.track) return;
  playerState.positionSec = Math.round((Number(miniPlayerSlider.value) / 1000) * playerState.durationSec);
  renderMiniPlayerProgress();
});

miniPlayerDismiss.addEventListener("click", dismissPlayer);

/* ---------- Navigation ---------- */

const screens = [...document.querySelectorAll(".screen")];
const railItems = [...document.querySelectorAll(".rail-item")];
const desktopNavItems = [...document.querySelectorAll(".desktop-nav__item")];
const desktopLeadingSlots = [...document.querySelectorAll("[data-desktop-leading]")];
const railIconNames = {
  home: { active: "homeFilled", inactive: "home" },
  library: { active: "libraryFilled", inactive: "library" },
  settings: { active: "settingsFilled", inactive: "settings" },
};

let activeScreen = "home";
let activeLibraryTab = "history";

function syncNavCollection(items, iconSelector, name) {
  items.forEach((item) => {
    const selected = item.dataset.nav === name;
    item.classList.toggle("is-active", selected);
    if (selected) item.setAttribute("aria-current", "page");
    else item.removeAttribute("aria-current");
    setIcon(
      item.querySelector(iconSelector),
      selected ? railIconNames[item.dataset.nav].active : railIconNames[item.dataset.nav].inactive,
    );
  });
}

function showScreen(name) {
  activeScreen = name;
  screens.forEach((screen) => {
    screen.hidden = screen.id !== `screen-${name}`;
  });
  desktopLeadingSlots.forEach((slot) => {
    slot.hidden = slot.dataset.desktopLeading !== name;
  });
  syncNavCollection(railItems, ".rail-item__indicator", name);
  syncNavCollection(desktopNavItems, ".desktop-nav__icon", name);
  if (name === "library") renderLibrary();
}

/* ---------- Library tabs ---------- */

const tabIndicators = [...document.querySelectorAll(".pill-tabs__indicator")];
const tabButtons = [...document.querySelectorAll(".pill-tab")];
const libraryList = document.getElementById("library-list");

function updateTabIcons() {
  tabButtons.forEach((tab) => {
    if (tab.dataset.tab === "history") setIcon(tab, "history");
    else if (tab.dataset.tab === "saved") {
      setIcon(tab, activeLibraryTab === "saved" ? "heartFilled" : "heart");
    } else if (tab.dataset.tab === "downloads") {
      setIcon(tab, activeLibraryTab === "downloads" ? "downloadDone" : "download");
    }
  });
}

function selectLibraryTab(tab) {
  activeLibraryTab = tab;
  const index = libraryTabOrder.indexOf(tab);
  tabButtons.forEach((button) => {
    button.setAttribute("aria-selected", String(button.dataset.tab === tab));
  });
  tabIndicators.forEach((indicator) => {
    indicator.style.transform = `translateX(${index * 100}%)`;
  });
  updateTabIcons();
  renderLibrary();
}

function syncListTopbar(list) {
  const topbar = list.closest(".screen")?.querySelector(".topbar");
  if (topbar) topbar.classList.toggle("is-scrolled", list.scrollTop > 2);
}

function renderLibrary() {
  renderList(libraryList, LIBRARY_DATA[activeLibraryTab], false);
  libraryList.scrollTop = 0;
  syncListTopbar(libraryList);
}

/* ---------- Settings: blocked tags & controls ---------- */

const BLOCKED_TAGS_COLLAPSED_LIMIT = 8;
const blockedTagsWrap = document.getElementById("blocked-tags-wrap");
const blockedTagsEl = document.getElementById("blocked-tags");
const blockedTagsCount = document.getElementById("blocked-tags-count");
const blockedTagInput = document.getElementById("blocked-tag-input");
let blockedTagsExpanded = false;

function renderBlockedTags() {
  blockedTagsCount.textContent = String(BLOCKED_TAGS.length);
  if (!BLOCKED_TAGS.length) {
    blockedTagsExpanded = false;
    blockedTagsWrap.innerHTML = `<p class="status-text">No blocked tags</p>`;
    return;
  }
  if (!blockedTagsWrap.contains(blockedTagsEl)) {
    blockedTagsWrap.innerHTML = "";
    blockedTagsWrap.appendChild(blockedTagsEl);
  }
  const hasOverflow = BLOCKED_TAGS.length > BLOCKED_TAGS_COLLAPSED_LIMIT;
  const visibleTags =
    hasOverflow && !blockedTagsExpanded
      ? BLOCKED_TAGS.slice(0, BLOCKED_TAGS_COLLAPSED_LIMIT)
      : BLOCKED_TAGS;
  const hiddenCount = BLOCKED_TAGS.length - visibleTags.length;

  const chipsMarkup = visibleTags
    .map(
      (tag) => `<button class="chip" type="button" data-tag="${esc(tag)}" aria-label="Remove tag ${esc(tag)}">
        ${esc(tag)}
        <span aria-hidden="true">${iconMarkup("close")}</span>
      </button>`,
    )
    .join("");
  const toggleMarkup = hasOverflow
    ? `<button class="chip chip--more" type="button" data-toggle-blocked="true">
        <span>${blockedTagsExpanded ? "Show less" : "Show more"}</span>
        <span aria-hidden="true">${iconMarkup(blockedTagsExpanded ? "expandLess" : "expandMore")}</span>
      </button>`
    : "";
  blockedTagsEl.innerHTML = chipsMarkup + toggleMarkup;
}

blockedTagsWrap.addEventListener("click", (event) => {
  const toggle = event.target.closest("[data-toggle-blocked]");
  if (toggle) {
    blockedTagsExpanded = !blockedTagsExpanded;
    renderBlockedTags();
    blockedTagsEl.classList.remove("is-animating");
    void blockedTagsEl.offsetWidth;
    blockedTagsEl.classList.add("is-animating");
    return;
  }
  const chip = event.target.closest(".chip[data-tag]");
  if (!chip) return;
  const idx = BLOCKED_TAGS.indexOf(chip.dataset.tag);
  if (idx >= 0) {
    BLOCKED_TAGS.splice(idx, 1);
    renderBlockedTags();
  }
});

blockedTagInput.addEventListener("keydown", (event) => {
  if (event.key !== "Enter") return;
  event.preventDefault();
  const normalized = normalizeTag(blockedTagInput.value);
  if (normalized && !BLOCKED_TAGS.includes(normalized)) {
    BLOCKED_TAGS.push(normalized);
    renderBlockedTags();
  }
  blockedTagInput.value = "";
});

/* -- Downloaded entries -- */
document.getElementById("clear-downloads-btn").addEventListener("click", () => {
  DOWNLOADS.length = 0;
  if (activeScreen === "library" && activeLibraryTab === "downloads") {
    renderLibrary();
  }
});

/* -- Media session service -- */
const mediaSessionSwitch = document.getElementById("media-session-switch");
const mediaSessionMeta = document.getElementById("media-session-meta");
let mediaSessionEnabled = true;

mediaSessionSwitch.addEventListener("click", () => {
  mediaSessionEnabled = !mediaSessionEnabled;
  mediaSessionSwitch.classList.toggle("is-checked", mediaSessionEnabled);
  mediaSessionSwitch.setAttribute("aria-checked", String(mediaSessionEnabled));
  mediaSessionMeta.textContent = mediaSessionEnabled
    ? "Enabled · Background & lock screen"
    : "Disabled · Foreground only";
});

/* -- Theme selector -- */
const themeOptionCards = [...document.querySelectorAll("[data-app-theme]")];

themeOptionCards.forEach((card) => {
  card.addEventListener("click", () => {
    const selected = card.dataset.appTheme;
    themeOptionCards.forEach((option) => {
      const isSelected = option.dataset.appTheme === selected;
      option.classList.toggle("is-selected", isSelected);
      option.setAttribute("aria-pressed", String(isSelected));
      option.querySelector(".theme-tile__badge").hidden = !isSelected;
    });
  });
});

/* -- Cloudflare clearance sections (hotaudio & audiochan) -- */
function bindClearanceSection(name) {
  const statusEl = document.getElementById(`${name}-status`);
  const checkBtn = document.getElementById(`${name}-check-btn`);
  const clearBtn = document.getElementById(`${name}-clear-btn`);
  let connected = false;

  function sync() {
    statusEl.textContent = connected ? "Clearance saved" : "No clearance saved";
    statusEl.classList.toggle("is-active", connected);
    checkBtn.textContent = connected ? "Re-check" : "Verify";
    clearBtn.hidden = !connected;
  }

  checkBtn.addEventListener("click", () => {
    connected = true;
    sync();
  });
  clearBtn.addEventListener("click", () => {
    connected = false;
    sync();
  });
}

bindClearanceSection("hotaudio");
bindClearanceSection("audiochan");

/* -- Encrypted backup -- */
const backupModeTabs = [...document.querySelectorAll("[data-backup-tab]")];
const backupPanelExport = document.getElementById("backup-panel-export");
const backupPanelImport = document.getElementById("backup-panel-import");
const backupExportPassword = document.getElementById("backup-export-password");
const backupSaveBtn = document.getElementById("backup-save-btn");
const backupCopyBtn = document.getElementById("backup-copy-btn");
const backupImportSource = document.getElementById("backup-import-source");
const backupImportPassword = document.getElementById("backup-import-password");
const backupImportBtn = document.getElementById("backup-import-btn");
const backupChooseFileBtn = document.getElementById("backup-choose-file-btn");
const backupModeChips = [...document.querySelectorAll("[data-import-mode]")];
const backupStatusEl = document.getElementById("backup-status");
let backupImportMode = "merge";

backupModeTabs.forEach((tab) => {
  tab.addEventListener("click", () => {
    const mode = tab.dataset.backupTab;
    backupModeTabs.forEach((btn) => {
      const selected = btn === tab;
      btn.classList.toggle("is-selected", selected);
      btn.setAttribute("aria-selected", String(selected));
    });
    backupPanelExport.hidden = mode !== "export";
    backupPanelImport.hidden = mode !== "import";
    const activePanel = mode === "export" ? backupPanelExport : backupPanelImport;
    activePanel.classList.remove("is-animating");
    void activePanel.offsetWidth;
    activePanel.classList.add("is-animating");
  });
});

function syncWrappingField(fieldInput) {
  const wrap = fieldInput.closest(".text-field--wrapping");
  if (wrap) wrap.classList.toggle("has-value", fieldInput.value !== "");
}

function syncBackupButtons() {
  const canExport = backupExportPassword.value.length > 0;
  backupSaveBtn.disabled = !canExport;
  backupCopyBtn.disabled = !canExport;
  backupImportBtn.disabled =
    backupImportSource.value.trim().length === 0 || backupImportPassword.value.length === 0;
}

backupExportPassword.addEventListener("input", syncBackupButtons);
backupImportPassword.addEventListener("input", syncBackupButtons);
backupImportSource.addEventListener("input", () => {
  backupImportSource.style.height = "auto";
  backupImportSource.style.height = `${Math.min(backupImportSource.scrollHeight, 64)}px`;
  syncWrappingField(backupImportSource);
  syncBackupButtons();
});

backupModeChips.forEach((chip) => {
  chip.addEventListener("click", () => {
    backupImportMode = chip.dataset.importMode;
    backupModeChips.forEach((btn) => {
      const selected = btn === chip;
      btn.classList.toggle("is-selected", selected);
      btn.setAttribute("aria-pressed", String(selected));
    });
  });
});

backupCopyBtn.addEventListener("click", () => {
  backupStatusEl.textContent = "Encrypted backup copied to clipboard";
  backupStatusEl.hidden = false;
});

backupSaveBtn.addEventListener("click", () => {
  backupStatusEl.textContent = "Backup saved";
  backupStatusEl.hidden = false;
});

backupImportBtn.addEventListener("click", () => {
  backupStatusEl.textContent = `Backup imported (${backupImportMode})`;
  backupStatusEl.hidden = false;
  backupImportSource.value = "";
  backupImportSource.style.height = "auto";
  backupImportPassword.value = "";
  syncWrappingField(backupImportSource);
  syncBackupButtons();
});

backupChooseFileBtn.addEventListener("click", () => {
  backupImportSource.value = "DAWNGASM-ENC-V1:preview-backup-payload";
  backupImportSource.style.height = "auto";
  backupImportSource.style.height = `${Math.min(backupImportSource.scrollHeight, 64)}px`;
  syncWrappingField(backupImportSource);
  syncBackupButtons();
  backupStatusEl.textContent = "Backup file loaded — enter password to import";
  backupStatusEl.hidden = false;
});

/* -- Cross-device sync -- */
const syncStatusEl = document.getElementById("sync-status");
const syncToggleConfigBtn = document.getElementById("sync-toggle-config");
const syncConfigBody = document.getElementById("sync-config-body");
const syncBackendChips = [...document.querySelectorAll("[data-sync-backend]")];
const syncRemotePlaceholder = document.getElementById("sync-remote-placeholder");
const syncRemoteUrl = document.getElementById("sync-remote-url");
const syncGistFilenameField = document.getElementById("sync-gist-filename-field");
const syncAuthTokenField = document.getElementById("sync-auth-token-field");
const syncAuthToken = document.getElementById("sync-auth-token");
const syncPassword = document.getElementById("sync-password");
const syncEnableBtn = document.getElementById("sync-enable-btn");

const SYNC_BACKEND_PLACEHOLDERS = {
  GITHUB_GIST: "Gist URL/ID (leave blank with PAT to create private gist)",
  HTTP: "https://server.example/dawngasm.txt",
  READ_ONLY_LINK: "https://... or GitHub Gist/blob URL",
};

const SYNC_BACKEND_LABELS = {
  GITHUB_GIST: "GitHub Gist",
  HTTP: "HTTP / WebDAV",
  READ_ONLY_LINK: "Read-only link",
};

let syncBackend = "GITHUB_GIST";
let syncConfigOpen = false;
let syncEnabled = false;

function setSyncConfigOpen(open) {
  syncConfigOpen = open;
  syncConfigBody.hidden = !open;
  if (open) {
    syncConfigBody.classList.remove("is-animating");
    void syncConfigBody.offsetWidth;
    syncConfigBody.classList.add("is-animating");
  }
  syncToggleConfigBtn.setAttribute("aria-expanded", String(open));
  syncToggleConfigBtn.textContent = open ? "Hide" : syncEnabled ? "Configure" : "Set up";
}

function syncEnableButtonState() {
  const hasPassword = syncPassword.value.length > 0;
  const hasEndpoint =
    syncRemoteUrl.value.trim().length > 0 ||
    (syncBackend === "GITHUB_GIST" && syncAuthToken.value.trim().length > 0);
  syncEnableBtn.disabled = !(hasPassword && hasEndpoint);
}

function updateSyncBackendUI() {
  const placeholder = SYNC_BACKEND_PLACEHOLDERS[syncBackend];
  syncRemotePlaceholder.textContent = placeholder;
  syncRemoteUrl.setAttribute("aria-label", placeholder);
  syncGistFilenameField.hidden = syncBackend !== "GITHUB_GIST";
  syncAuthTokenField.hidden = syncBackend === "READ_ONLY_LINK";
  const authPlaceholder =
    syncBackend === "GITHUB_GIST"
      ? "GitHub PAT (gist scope)"
      : "Optional Authorization header (Bearer ...)";
  syncAuthToken.placeholder = authPlaceholder;
  syncAuthToken.setAttribute("aria-label", authPlaceholder);
  syncEnableButtonState();
}

syncToggleConfigBtn.addEventListener("click", () => {
  setSyncConfigOpen(!syncConfigOpen);
});

syncBackendChips.forEach((chip) => {
  chip.addEventListener("click", () => {
    syncBackend = chip.dataset.syncBackend;
    syncBackendChips.forEach((btn) => {
      const selected = btn === chip;
      btn.classList.toggle("is-selected", selected);
      btn.setAttribute("aria-pressed", String(selected));
    });
    updateSyncBackendUI();
    if (!syncConfigOpen) setSyncConfigOpen(true);
  });
});

syncRemoteUrl.addEventListener("input", () => {
  syncWrappingField(syncRemoteUrl);
  syncEnableButtonState();
});
syncAuthToken.addEventListener("input", syncEnableButtonState);
syncPassword.addEventListener("input", syncEnableButtonState);

syncEnableBtn.addEventListener("click", () => {
  syncEnabled = true;
  syncStatusEl.textContent = `Enabled · ${SYNC_BACKEND_LABELS[syncBackend]}`;
  syncStatusEl.classList.add("is-active");
  syncPassword.value = "";
  syncAuthToken.value = "";
  syncEnableBtn.textContent = "Update & Sync";
  syncEnableButtonState();
  setSyncConfigOpen(false);
});

/* ---------- Boot ---------- */

document.querySelectorAll("[data-icon]").forEach((placeholder) => {
  placeholder.outerHTML = iconMarkup(placeholder.dataset.icon);
});

renderBlockedTags();

const homeList = document.getElementById("home-list");
renderList(homeList, FEED, true);
bindListInteractions(homeList, () => FEED);
bindListInteractions(libraryList, () => LIBRARY_DATA[activeLibraryTab]);

homeList.addEventListener("scroll", () => syncListTopbar(homeList), { passive: true });
libraryList.addEventListener("scroll", () => syncListTopbar(libraryList), { passive: true });

railItems.forEach((item) => {
  item.addEventListener("click", () => showScreen(item.dataset.nav));
});

desktopNavItems.forEach((item) => {
  item.addEventListener("click", () => showScreen(item.dataset.nav));
});

tabButtons.forEach((button) => {
  button.addEventListener("click", () => selectLibraryTab(button.dataset.tab));
});

showScreen("home");
selectLibraryTab("history");

/* ---------- Search sheet ---------- */
/*
 * Mirrors SearchSheet.kt: a modal sheet with a text field, tag pickers with
 * suggestion pills, sort/window/host dropdowns, an applied-query preview and
 * a filled Search action.
 */

const SORT_OPTIONS = [
  { value: "top", label: "Top" },
  { value: "new", label: "New" },
  { value: "relevance", label: "Relevance" },
];

const WINDOW_OPTIONS = [
  { value: "day", label: "Past day" },
  { value: "week", label: "Past week" },
  { value: "month", label: "Past month" },
  { value: "year", label: "Past year" },
  { value: "all", label: "All time" },
];

const HOST_OPTIONS = [
  { value: "all", label: "All hosts" },
  { value: "soundgasm", label: "Soundgasm" },
  { value: "whyp", label: "Whyp" },
  { value: "audiochan", label: "Audiochan" },
  { value: "hotaudio", label: "Hotaudio" },
];

const TAG_LOOKUP = [
  { label: "f4m", count: 48213 },
  { label: "m4f", count: 32104 },
  { label: "script fill", count: 21460 },
  { label: "fdom", count: 18207 },
  { label: "fsub", count: 12610 },
  { label: "m4m", count: 9840 },
  { label: "creampie", count: 9128 },
  { label: "blowjob", count: 8704 },
  { label: "asmr", count: 7382 },
  { label: "f4f", count: 6405 },
  { label: "gfe", count: 6218 },
  { label: "bfe", count: 5487 },
  { label: "ff4m", count: 5102 },
  { label: "tomboy", count: 3810 },
  { label: "catgirl", count: 2415 },
  { label: "mm4f", count: 2206 },
  { label: "incest", count: 2130 },
  { label: "aftercare", count: 1904 },
  { label: "sleep aid", count: 1633 },
  { label: "mommydom", count: 1487 },
];

const AUTHOR_LOOKUP = [
  { label: "Ivy_WildeVA", count: 24600 },
  { label: "beegeewanders", count: 22000 },
  { label: "Audio_Allure", count: 15900 },
  { label: "alekiser", count: 14300 },
  { label: "LookingForMyBlueSky", count: 17000 },
  { label: "Lustful_Crunch", count: 2900 },
  { label: "Daisy4y4D4y", count: 1200 },
  { label: "BubblesyPressure", count: 904 },
  { label: "CocoKymmieVA", count: 862 },
];

const searchLayer = document.getElementById("search-layer");
const searchRows = [
  document.getElementById("search-row"),
  document.getElementById("desktop-search-row"),
].map((row) => ({
  row,
  text: row.querySelector(".searchbar__text"),
  clear: row.querySelector(".searchbar__clear"),
}));
const searchText = document.getElementById("search-text");
const searchTextClear = document.getElementById("search-text-clear");
const suggestionsEl = document.getElementById("search-suggestions");
const previewEl = document.getElementById("search-preview");
const previewText = document.getElementById("search-preview-text");
const menuEl = document.getElementById("search-menu");

const searchState = {
  sort: "top",
  window: "all",
  host: "all",
};

const tagFields = {};
let activeTagField = null;
let menuOwner = null;

/* -- helpers -- */

const compact = (value) =>
  value >= 1000 ? `${(value / 1000).toFixed(1).replace(/\.0$/, "")}k` : String(value);

function normalizeTag(raw) {
  let tag = String(raw).trim().replace(/^-/, "").trim();
  if (tag.length >= 2 && tag.startsWith("[") && tag.endsWith("]")) {
    tag = tag.slice(1, -1).trim();
  }
  return tag.toLowerCase().replace(/\s+/g, " ").trim();
}

function parseTagList(csv) {
  return csv
    .split(",")
    .map(normalizeTag)
    .filter((tag, index, list) => tag && list.indexOf(tag) === index);
}

/* -- dropdowns -- */

function closeMenu() {
  if (!menuOwner) return;
  menuOwner.classList.remove("is-open");
  menuOwner = null;
  menuEl.hidden = true;
  menuEl.innerHTML = "";
}

function openMenu(dropdown, options, current, onSelect) {
  closeMenu();
  menuEl.innerHTML = options
    .map(
      (option) => `<button class="menu__item${option.value === current ? " is-selected" : ""}"
        type="button" role="option" aria-selected="${option.value === current}"
        data-value="${option.value}">${option.label}</button>`,
    )
    .join("");
  menuEl.hidden = false;
  dropdown.classList.add("is-open");
  menuOwner = dropdown;

  const rect = dropdown.getBoundingClientRect();
  const bounds = appShell.getBoundingClientRect();
  const width = Math.min(Math.max(rect.width, 180), bounds.width - 16);
  menuEl.style.width = `${width}px`;
  menuEl.style.left = `${Math.max(bounds.left + 8, Math.min(rect.left, bounds.right - width - 8))}px`;
  const height = menuEl.offsetHeight;
  let top = rect.bottom + 6;
  if (top + height > bounds.bottom - 8) {
    top = Math.max(bounds.top + 8, rect.top - height - 6);
  }
  menuEl.style.top = `${top}px`;

  menuEl.onclick = (event) => {
    const item = event.target.closest(".menu__item");
    if (!item) return;
    onSelect(item.dataset.value);
    closeMenu();
  };
}

const DROPDOWN_CONFIG = {
  sort: SORT_OPTIONS,
  window: WINDOW_OPTIONS,
  host: HOST_OPTIONS,
};

document.querySelectorAll("[data-dropdown]").forEach((dropdown) => {
  const kind = dropdown.dataset.dropdown;
  const valueEl = dropdown.querySelector(".dropdown__value");
  dropdown.addEventListener("click", (event) => {
    event.stopPropagation();
    if (menuOwner === dropdown) {
      closeMenu();
      return;
    }
    const options = DROPDOWN_CONFIG[kind];
    openMenu(dropdown, options, searchState[kind], (value) => {
      searchState[kind] = value;
      valueEl.textContent = options.find((option) => option.value === value).label;
      updatePreview();
    });
  });
});

document.addEventListener("click", (event) => {
  if (event.target.closest("#search-menu")) return;
  closeMenu();
});

/* -- tag fields -- */

function syncTagField(field) {
  field.classList.toggle("has-value", field.querySelector("input").value.trim() !== "");
}

function renderSuggestions(key) {
  if (!key) {
    suggestionsEl.hidden = true;
    suggestionsEl.innerHTML = "";
    return;
  }

  const input = tagFields[key].input;
  const segments = input.value.split(",");
  const draft = segments[segments.length - 1].trim();
  if (!draft) {
    suggestionsEl.hidden = true;
    suggestionsEl.innerHTML = "";
    return;
  }

  const prefix = draft.toLowerCase().replace(/^u\//, "");
  const chosen = new Set(
    segments
      .slice(0, -1)
      .map(normalizeTag)
      .filter(Boolean),
  );
  const source = key === "author" ? AUTHOR_LOOKUP : TAG_LOOKUP;
  const items = source
    .filter(
      (item) =>
        item.label.toLowerCase().startsWith(prefix) &&
        !chosen.has(item.label.toLowerCase()),
    )
    .slice(0, 6);

  if (!items.length) {
    suggestionsEl.hidden = true;
    suggestionsEl.innerHTML = "";
    return;
  }

  suggestionsEl.innerHTML = items
    .map(
      (item) => `<button class="suggestion" type="button" data-suggestion="${esc(item.label)}">
        ${iconMarkup("add")}
        ${esc(item.label)}
        <span class="suggestion__count">${compact(item.count)}</span>
      </button>`,
    )
    .join("");
  suggestionsEl.hidden = false;
}

document.querySelectorAll("[data-tag-field]").forEach((field) => {
  const key = field.dataset.tagField;
  const input = field.querySelector("input");
  tagFields[key] = { field, input };

  input.addEventListener("input", () => {
    syncTagField(field);
    activeTagField = key;
    renderSuggestions(key);
    updatePreview();
  });

  input.addEventListener("focus", () => {
    activeTagField = key;
    renderSuggestions(key);
  });

  input.addEventListener("blur", () => {
    window.setTimeout(() => {
      if (activeTagField === key && !field.contains(document.activeElement)) {
        activeTagField = null;
        renderSuggestions(null);
      }
    }, 120);
  });
});

suggestionsEl.addEventListener("pointerdown", (event) => {
  const button = event.target.closest(".suggestion");
  if (!button || !activeTagField) return;
  event.preventDefault();

  const { field, input } = tagFields[activeTagField];
  const label = button.dataset.suggestion;
  const segments = input.value.split(",").map((segment) => segment.trim());
  segments[segments.length - 1] = label;
  input.value = `${segments.filter(Boolean).join(", ")}, `;
  syncTagField(field);
  input.focus();
  renderSuggestions(null);
  updatePreview();
});

/* -- preview -- */

function buildSummary() {
  const parts = [];
  const text = searchText.value.trim();
  if (text) parts.push(text);
  parseTagList(tagFields.include.input.value).forEach((tag) => parts.push(`[${tag}]`));
  parseTagList(tagFields.block.input.value).forEach((tag) => parts.push(`-[${tag}]`));
  parseTagList(tagFields.author.input.value).forEach((tag) => parts.push(`author:${tag}`));
  if (searchState.host !== "all") parts.push(`host:${searchState.host}`);
  return parts.join(" ");
}

function updatePreview() {
  const summary = buildSummary();
  previewText.textContent = summary;
  previewEl.hidden = summary === "";
  return summary;
}

function setSearchRowQuery(summary) {
  const hasQuery = summary !== "";
  searchRows.forEach(({ row, text, clear }) => {
    row.classList.toggle("has-query", hasQuery);
    text.textContent = summary || "Search titles and tags";
    clear.hidden = !hasQuery;
  });
}

function resetFilters() {
  searchText.value = "";
  searchTextClear.hidden = true;
  Object.values(tagFields).forEach(({ field, input }) => {
    input.value = "";
    field.classList.remove("has-value");
  });
  searchState.sort = "top";
  searchState.window = "all";
  searchState.host = "all";
  document.querySelectorAll("[data-dropdown]").forEach((dropdown) => {
    const kind = dropdown.dataset.dropdown;
    dropdown.querySelector(".dropdown__value").textContent = DROPDOWN_CONFIG[kind].find(
      (option) => option.value === searchState[kind],
    ).label;
  });
  suggestionsEl.hidden = true;
  updatePreview();
}

/* -- open / close -- */

let searchCloseTimer = null;

function openSearch() {
  if (searchCloseTimer) {
    window.clearTimeout(searchCloseTimer);
    searchCloseTimer = null;
  }
  searchLayer.classList.remove("is-closing");
  searchLayer.hidden = false;
  closeMenu();
}

function closeSearch() {
  if (searchLayer.hidden || searchLayer.classList.contains("is-closing")) return;
  closeMenu();
  activeTagField = null;
  suggestionsEl.hidden = true;
  searchLayer.classList.add("is-closing");
  searchCloseTimer = window.setTimeout(() => {
    searchLayer.hidden = true;
    searchLayer.classList.remove("is-closing");
    searchCloseTimer = null;
  }, 200);
}

document.querySelectorAll("[data-search-dismiss]").forEach((element) => {
  element.addEventListener("click", closeSearch);
});

searchRows.forEach(({ row, clear }) => {
  row.addEventListener("click", openSearch);
  row.addEventListener("keydown", (event) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      openSearch();
    }
  });
  clear.addEventListener("click", (event) => {
    event.stopPropagation();
    resetFilters();
    setSearchRowQuery("");
  });
});

document.querySelector(".fab").addEventListener("click", openSearch);

searchText.addEventListener("input", () => {
  searchTextClear.hidden = searchText.value === "";
  updatePreview();
});

searchTextClear.addEventListener("click", () => {
  searchText.value = "";
  searchTextClear.hidden = true;
  updatePreview();
  searchText.focus();
});

document.getElementById("search-clear-all").addEventListener("click", () => {
  resetFilters();
  searchText.focus();
});

document.getElementById("search-submit").addEventListener("click", () => {
  const summary = updatePreview();
  setSearchRowQuery(summary);
  closeSearch();
});

document.addEventListener("keydown", (event) => {
  if ((event.ctrlKey || event.metaKey) && (event.key.toLowerCase() === "k" || event.key.toLowerCase() === "f")) {
    event.preventDefault();
    openSearch();
    searchText.focus();
    return;
  }

  if (event.key === "Escape") {
    if (!menuEl.hidden) {
      closeMenu();
      return;
    }
    if (!searchLayer.hidden) {
      closeSearch();
      return;
    }
    if (playerState.expanded) {
      playerState.expanded = false;
      renderMiniPlayer();
      return;
    }
    if (activeScreen !== "home") {
      showScreen("home");
    }
    return;
  }

  if (!searchLayer.hidden || event.ctrlKey || event.metaKey || event.altKey) return;
  const tag = event.target?.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || event.target?.isContentEditable) return;
  if (!playerState.track) return;

  if (event.key === " " && tag !== "BUTTON") {
    event.preventDefault();
    miniPlayerPlay.click();
  } else if (event.key === "ArrowLeft") {
    event.preventDefault();
    playerState.positionSec = Math.max(0, playerState.positionSec - 10);
    renderMiniPlayerProgress();
  } else if (event.key === "ArrowRight") {
    event.preventDefault();
    playerState.positionSec = Math.min(playerState.durationSec, playerState.positionSec + 10);
    renderMiniPlayerProgress();
  }
});

/* ---------- Color Studio (live theme customizer) ---------- */

const THEME_STORAGE_KEY = "dawngasm-prototype-theme";

const THEME_GROUPS = [
  {
    title: "Surfaces",
    tokens: [
      { key: "--background", label: "App background" },
      { key: "--surface-container-low", label: "Card & sheet" },
      { key: "--surface-container", label: "Panels & menus" },
      { key: "--surface-container-high", label: "Elevated controls" },
      { key: "--surface-variant", label: "Chips & variant" },
      { key: "--post-hover-bg", label: "Post hover" },
      { key: "--post-playing-bg", label: "Selected post" },
    ],
  },
  {
    title: "Accents",
    tokens: [
      { key: "--primary", label: "Primary accent" },
      { key: "--on-primary", label: "Text on primary" },
      { key: "--primary-container", label: "Primary container" },
      { key: "--on-primary-container", label: "Text on container" },
      { key: "--blue-accent", label: "Secondary accent" },
      { key: "--secondary-container", label: "Active nav pill" },
      { key: "--on-secondary-container", label: "Active nav text" },
    ],
  },
  {
    title: "Text",
    tokens: [
      { key: "--on-background", label: "Title / main text" },
      { key: "--on-surface", label: "Card text" },
      { key: "--on-surface-variant", label: "Muted metadata" },
    ],
  },
  {
    title: "Borders",
    tokens: [
      { key: "--border-subtle", label: "Post & panel border" },
      { key: "--border-hover", label: "Hover / selected border" },
      { key: "--border-input", label: "Input outline" },
    ],
  },
];

const THEME_PRESETS = [
  {
    name: "Blue-Black & Pink",
    dots: ["#070a12", "#111829", "#ff4fa3"],
    values: null,
  },
  {
    name: "Saikou",
    dots: ["#0e0c0c", "#1c1c1c", "#f58fba"],
    values: {
      "--background": "#0e0c0c",
      "--surface-container-low": "#171717",
      "--surface-container": "#1c1c1c",
      "--surface-container-high": "#262626",
      "--surface-variant": "#303030",
      "--post-hover-bg": "#1c1c1c",
      "--post-playing-bg": "#1c1c1c",
      "--primary": "#f58fba",
      "--on-primary": "#33081c",
      "--primary-container": "#8f2857",
      "--on-primary-container": "#ffdbe9",
      "--blue-accent": "#91a6ff",
      "--secondary-container": "#262626",
      "--on-secondary-container": "#eeeeee",
      "--on-background": "#eeeeee",
      "--on-surface": "#eeeeee",
      "--on-surface-variant": "rgba(238, 238, 238, 0.66)",
      "--border-subtle": "rgba(255, 255, 255, 0.14)",
      "--border-hover": "#ff007f",
      "--border-input": "rgba(145, 166, 255, 0.45)",
    },
  },
  {
    name: "Saikou Slate",
    dots: ["#0a0a0a", "#101010", "#ff007f"],
    values: {
      "--background": "#0a0a0a",
      "--surface-container-low": "#171717",
      "--surface-container": "#1c1c1c",
      "--surface-container-high": "#262626",
      "--surface-variant": "#303030",
      "--post-hover-bg": "#1c1c1c",
      "--post-playing-bg": "#1c1c1c",
      "--primary": "#ff007f",
      "--on-primary": "#ffffff",
      "--primary-container": "#c50053",
      "--on-primary-container": "#ffd9e9",
      "--blue-accent": "#91a6ff",
      "--secondary-container": "#262626",
      "--on-secondary-container": "#eeeeee",
      "--on-background": "#eeeeee",
      "--on-surface": "#eeeeee",
      "--on-surface-variant": "rgba(238, 238, 238, 0.66)",
      "--border-subtle": "rgba(255, 255, 255, 0.12)",
      "--border-hover": "#ff007f",
      "--border-input": "rgba(145, 166, 255, 0.3)",
    },
  },
  {
    name: "Saikou × Blue-Pink",
    dots: ["#080b14", "#5b9bff", "#ff4fa3"],
    values: {
      "--background": "#080b14",
      "--surface-container-low": "#0e1320",
      "--surface-container": "#141b2d",
      "--surface-container-high": "#1c263d",
      "--surface-variant": "#24314f",
      "--post-hover-bg": "#12192b",
      "--post-playing-bg": "#1e1629",
      "--primary": "#f58fba",
      "--on-primary": "#33081c",
      "--primary-container": "#8f2857",
      "--on-primary-container": "#ffdbe9",
      "--blue-accent": "#5b9bff",
      "--secondary-container": "#18325c",
      "--on-secondary-container": "#dceaff",
      "--on-background": "#eef4ff",
      "--on-surface": "#f1f6ff",
      "--on-surface-variant": "#8fa4cc",
      "--border-subtle": "rgba(91, 155, 255, 0.15)",
      "--border-hover": "#ff4fa3",
      "--border-input": "rgba(91, 155, 255, 0.32)",
    },
  },
  {
    name: "Saikou × Cyan-Pink",
    dots: ["#090c0e", "#22d3ee", "#ff4fa3"],
    values: {
      "--background": "#090c0e",
      "--surface-container-low": "#101518",
      "--surface-container": "#161d21",
      "--surface-container-high": "#1e282e",
      "--surface-variant": "#27343c",
      "--post-hover-bg": "#141a1e",
      "--post-playing-bg": "#1e1622",
      "--primary": "#f58fba",
      "--on-primary": "#33081c",
      "--primary-container": "#8f2857",
      "--on-primary-container": "#ffdbe9",
      "--blue-accent": "#22d3ee",
      "--secondary-container": "#123b45",
      "--on-secondary-container": "#cffafe",
      "--on-background": "#eefafd",
      "--on-surface": "#f0fbfd",
      "--on-surface-variant": "#8eb2bc",
      "--border-subtle": "rgba(34, 211, 238, 0.16)",
      "--border-hover": "#ff4fa3",
      "--border-input": "rgba(34, 211, 238, 0.32)",
    },
  },
  {
    name: "Rosewood",
    dots: ["#140d10", "#22161b", "#ffb3c6"],
    values: {
      "--background": "#140d10",
      "--surface-container-low": "#1c1216",
      "--surface-container": "#22161b",
      "--surface-container-high": "#2d1e24",
      "--surface-variant": "#3d2931",
      "--post-hover-bg": "#24171d",
      "--post-playing-bg": "#2b1a22",
      "--primary": "#ffb3c6",
      "--on-primary": "#3e0a1d",
      "--primary-container": "#6f253c",
      "--on-primary-container": "#ffd9e2",
      "--blue-accent": "#f48fb1",
      "--secondary-container": "#3a252d",
      "--on-secondary-container": "#ffe6ed",
      "--on-background": "#fdf2f5",
      "--on-surface": "#faebef",
      "--on-surface-variant": "#b89ba5",
      "--border-subtle": "rgba(255, 179, 198, 0.16)",
      "--border-hover": "#ff6ea0",
      "--border-input": "rgba(255, 179, 198, 0.34)",
    },
  },
  {
    name: "Midnight Violet",
    dots: ["#0b0914", "#161228", "#c084fc"],
    values: {
      "--background": "#0b0914",
      "--surface-container-low": "#120f21",
      "--surface-container": "#161228",
      "--surface-container-high": "#201a3a",
      "--surface-variant": "#2f2752",
      "--post-hover-bg": "#1a1530",
      "--post-playing-bg": "#21193b",
      "--primary": "#c084fc",
      "--on-primary": "#240840",
      "--primary-container": "#5b21b6",
      "--on-primary-container": "#f3e8ff",
      "--blue-accent": "#818cf8",
      "--secondary-container": "#2e1f4d",
      "--on-secondary-container": "#ede9fe",
      "--on-background": "#f5f3ff",
      "--on-surface": "#f3f0ff",
      "--on-surface-variant": "#a79ec7",
      "--border-subtle": "rgba(192, 132, 252, 0.18)",
      "--border-hover": "#d946ef",
      "--border-input": "rgba(192, 132, 252, 0.34)",
    },
  },
  {
    name: "Emerald Slate",
    dots: ["#07110e", "#0f1f1a", "#34d399"],
    values: {
      "--background": "#07110e",
      "--surface-container-low": "#0c1915",
      "--surface-container": "#0f1f1a",
      "--surface-container-high": "#162b24",
      "--surface-variant": "#214036",
      "--post-hover-bg": "#12241e",
      "--post-playing-bg": "#152b24",
      "--primary": "#34d399",
      "--on-primary": "#03261b",
      "--primary-container": "#065f46",
      "--on-primary-container": "#d1fae5",
      "--blue-accent": "#38bdf8",
      "--secondary-container": "#134e3a",
      "--on-secondary-container": "#d1fae5",
      "--on-background": "#ecfdf5",
      "--on-surface": "#ecfdf5",
      "--on-surface-variant": "#8eb8a8",
      "--border-subtle": "rgba(52, 211, 153, 0.16)",
      "--border-hover": "#10b981",
      "--border-input": "rgba(52, 211, 153, 0.32)",
    },
  },
];

const themeStudio = document.getElementById("theme-studio");
const themeToggleBtn = document.getElementById("theme-studio-toggle");
const themeCloseBtn = document.getElementById("theme-studio-close");
const themePresetsEl = document.getElementById("theme-presets");
const themeGroupsEl = document.getElementById("theme-groups");
const themeResetBtn = document.getElementById("theme-reset");
const themeCopyBtn = document.getElementById("theme-copy-css");

const rootStyle = document.documentElement.style;
const defaultThemeValues = {};
const computedRoot = getComputedStyle(document.documentElement);
THEME_GROUPS.forEach((group) => {
  group.tokens.forEach(({ key }) => {
    defaultThemeValues[key] = computedRoot.getPropertyValue(key).trim();
  });
});

let themeOverrides = {};
try {
  const saved = JSON.parse(localStorage.getItem(THEME_STORAGE_KEY) || "{}");
  if (saved && typeof saved === "object") themeOverrides = saved;
} catch {
  themeOverrides = {};
}

function toHexColor(value) {
  const trimmed = String(value || "").trim();
  if (/^#[0-9a-f]{6}$/i.test(trimmed)) return trimmed.toLowerCase();
  if (/^#[0-9a-f]{3}$/i.test(trimmed)) {
    const [, r, g, b] = trimmed;
    return `#${r}${r}${g}${g}${b}${b}`.toLowerCase();
  }
  const match = trimmed.match(/rgba?\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)/i);
  if (match) {
    const hex = [match[1], match[2], match[3]]
      .map((n) => Math.max(0, Math.min(255, Number(n))).toString(16).padStart(2, "0"))
      .join("");
    return `#${hex}`;
  }
  return "#000000";
}

function applyThemeOverrides() {
  Object.keys(defaultThemeValues).forEach((key) => {
    if (themeOverrides[key]) rootStyle.setProperty(key, themeOverrides[key]);
    else rootStyle.removeProperty(key);
  });
}

function saveThemeOverrides() {
  try {
    if (Object.keys(themeOverrides).length) {
      localStorage.setItem(THEME_STORAGE_KEY, JSON.stringify(themeOverrides));
    } else {
      localStorage.removeItem(THEME_STORAGE_KEY);
    }
  } catch {
    // Ignore storage errors in restricted contexts
  }
}

function syncThemeInputs() {
  themeGroupsEl.querySelectorAll(".theme-row").forEach((row) => {
    const key = row.dataset.token;
    const value = themeOverrides[key] ?? defaultThemeValues[key];
    row.querySelector(".theme-row__picker").value = toHexColor(value);
    row.querySelector(".theme-row__hex").value = value;
  });
}

function renderThemeStudio() {
  themePresetsEl.innerHTML = THEME_PRESETS.map(
    (preset, index) => `<button class="theme-preset" type="button" data-preset="${index}">
      <span class="theme-preset__dots">${preset.dots
        .map((c) => `<span class="theme-preset__dot" style="background:${c}"></span>`)
        .join("")}</span>
      <span>${esc(preset.name)}</span>
    </button>`,
  ).join("");

  themeGroupsEl.innerHTML = THEME_GROUPS.map(
    (group) => `<div class="theme-group">
      <h3 class="theme-group__title">${esc(group.title)}</h3>
      ${group.tokens
        .map(({ key, label }) => {
          const val = themeOverrides[key] ?? defaultThemeValues[key];
          return `<div class="theme-row" data-token="${esc(key)}">
            <label class="theme-row__label">${esc(label)}</label>
            <input class="theme-row__picker" type="color" value="${esc(toHexColor(val))}" aria-label="${esc(label)} color picker">
            <input class="theme-row__hex" type="text" value="${esc(val)}" aria-label="${esc(label)} color value">
          </div>`;
        })
        .join("")}
    </div>`,
  ).join("");
}

applyThemeOverrides();
renderThemeStudio();

themeToggleBtn.addEventListener("click", () => {
  const open = themeStudio.hidden;
  themeStudio.hidden = !open;
  themeToggleBtn.setAttribute("aria-expanded", String(open));
});

themeCloseBtn.addEventListener("click", () => {
  themeStudio.hidden = true;
  themeToggleBtn.setAttribute("aria-expanded", "false");
});

themePresetsEl.addEventListener("click", (event) => {
  const btn = event.target.closest("[data-preset]");
  if (!btn) return;
  const preset = THEME_PRESETS[Number(btn.dataset.preset)];
  themeOverrides = preset?.values ? { ...preset.values } : {};
  applyThemeOverrides();
  saveThemeOverrides();
  syncThemeInputs();
});

themeGroupsEl.addEventListener("input", (event) => {
  const row = event.target.closest(".theme-row");
  if (!row) return;
  const key = row.dataset.token;
  if (event.target.classList.contains("theme-row__picker")) {
    const hex = event.target.value;
    themeOverrides[key] = hex;
    row.querySelector(".theme-row__hex").value = hex;
    applyThemeOverrides();
    saveThemeOverrides();
  } else if (event.target.classList.contains("theme-row__hex")) {
    const val = event.target.value.trim();
    if (val && CSS.supports("color", val)) {
      themeOverrides[key] = val;
      row.querySelector(".theme-row__picker").value = toHexColor(val);
      applyThemeOverrides();
      saveThemeOverrides();
    }
  }
});

themeResetBtn.addEventListener("click", () => {
  themeOverrides = {};
  applyThemeOverrides();
  saveThemeOverrides();
  syncThemeInputs();
});

themeCopyBtn.addEventListener("click", async () => {
  const lines = Object.keys(defaultThemeValues).map((key) => {
    const val = themeOverrides[key] ?? defaultThemeValues[key];
    return `  ${key}: ${val};`;
  });
  const css = `:root {\n${lines.join("\n")}\n}`;
  try {
    await navigator.clipboard.writeText(css);
    themeCopyBtn.textContent = "Copied!";
    window.setTimeout(() => {
      themeCopyBtn.textContent = "Copy CSS";
    }, 1400);
  } catch {
    themeCopyBtn.textContent = "Copy failed";
    window.setTimeout(() => {
      themeCopyBtn.textContent = "Copy CSS";
    }, 1400);
  }
});
