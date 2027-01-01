export type Route = 'Gallery' | 'GalleryLocal' | 'Stats' | 'Settings';

export const ROUTES: { id: Route; label: string }[] = [
  { id: 'Gallery', label: 'Gallery' },
  { id: 'GalleryLocal', label: 'Local' },
  { id: 'Stats', label: 'Stats' },
  { id: 'Settings', label: 'Settings' }
];

export const ROUTE_TITLES: Record<Route, string> = {
  Gallery: 'Gallery',
  GalleryLocal: 'Local Gallery',
  Stats: 'Stats',
  Settings: 'Settings'
};
