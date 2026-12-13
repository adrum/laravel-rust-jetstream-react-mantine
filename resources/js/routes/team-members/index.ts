import { routeWithParams } from '@/lib/route';

export const store = routeWithParams('post', '/teams/{team}/members');
export const update = routeWithParams('put', '/teams/{team}/members/{user}');
export const destroy = routeWithParams(
  'delete',
  '/teams/{team}/members/{user}',
);
