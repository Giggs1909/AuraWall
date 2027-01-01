export type WallpaperType = 'Video' | 'GIF' | 'Shader' | 'Image' | 'WebGL' | 'Web';
export type FilterType = 'None' | 'Warm' | 'Cool' | 'BW' | 'Vibrant';

export interface Wallpaper {
  id: string;
  name: string;
  type: WallpaperType;
  originalPath: string;
  optimizedPath: string;
  thumbnailPath: string;
  resolution: string;
  fps: number;
  sizeMB: number;
  gpuUsage: number;
  favorite: boolean;
  volume: number; // 0-100
  speed: number; // 0.5-2.0
  filter: FilterType;
  parallax: number; // 0-100
  builtin?: boolean;
  // Optional metadata for imported / local gallery entries.
  author?: string;
  version?: string;
  added?: string;
  popularity?: number;
}

export type OptimizeMode = 'ultra' | 'balanced' | 'gacor';

export interface OptimizeProgress {
  id: string;
  percent: number;
  status: 'running' | 'done' | 'error';
  message?: string;
  output?: string;
}

export interface GeneratedShader {
  matched: boolean;
  template: string | null;
  source?: string;
  suggestions: string[];
}

export interface CompanionInfo {
  url: string;
  token: string;
  lan?: boolean;
}

export interface WeatherKudus {
  precipitation: number; // 0..1
}

export type WidgetType = 'Clock' | 'Date' | 'Weather' | 'GPUMeter' | 'NowPlaying' | 'Todo';

export interface Widget {
  id: string;
  type: WidgetType;
  x: number;
  y: number;
  width: number;
  height: number;
  wallpaperId: string; // "all" for every wallpaper
}

export interface PlaylistItem {
  time: string;
  wallpaperId: string;
}

export type Mode = 'Ultra Light' | 'Balanced' | 'Gacor';
export type LayoutPreset = 'Mac' | 'iOS' | 'Minimal' | 'Pro' | 'Custom';
export type ThemeMode = 'Light' | 'Dark' | 'Auto';
export type ShadowLevel = 'Soft' | 'Thick' | 'Off';
export type FontChoice = 'Inter' | 'SF Pro' | 'Geist' | 'System';
export type AnimationLevel = 'Full' | 'Low' | 'Off';
export type AnimationSpeed = 'Slow' | 'Normal' | 'Fast';
export type MagneticStrength = 'Soft' | 'Medium' | 'Strong';
export type MultiMonitorMode = 'Span' | 'PerMonitor' | 'Mirror';

export interface Config {
  mode: Mode;
  layoutPreset: LayoutPreset;
  theme: ThemeMode;
  accent: string;
  radius: number; // 0-32
  shadow: ShadowLevel;
  cardOpacity: number; // 60-100
  font: FontChoice;
  animation: AnimationLevel;
  animationSpeed: AnimationSpeed;
  magneticOn: boolean;
  magneticStrength: MagneticStrength;
  smartPauseOn: boolean;
  playlistOn: boolean;
  playlist: PlaylistItem[];
  multiMonitorMode: MultiMonitorMode;
  widgets: Widget[];
  companionToken: string; // 6 digits
  lastWallpaper?: string; // store id of the last applied wallpaper, restored on startup
}

export interface GpuStats {
  cpu: number;
  gpu: number;
  ram: number;
}

export interface PlatformItem {
  id: string;
  title: string;
  thumb: string;
  url: string;
  resolution: string;
  kind: string;
  source: string;
}
