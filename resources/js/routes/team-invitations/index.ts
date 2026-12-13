import { routeWithParams } from '@/lib/route';

export const accept = routeWithParams('get', '/team-invitations/{invitation}');
export const destroy = routeWithParams(
  'delete',
  '/team-invitations/{invitation}',
);
