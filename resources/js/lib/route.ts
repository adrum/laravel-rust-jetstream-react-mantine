type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

type QueryParams = Record<string, string | number | boolean | null | undefined>;

type Param = string | number | { id: string | number };

export type RouteArgs = Param | Param[] | Record<string, Param>;

export type RouteOptions = {
  query?: QueryParams;
};

export type RouteDefinition<TMethod extends Method> = {
  url: string;
  method: TMethod;
};

export type RouteFormDefinition<TMethod extends Method> = {
  action: string;
  method: TMethod;
};

export type Route<TMethod extends Method> = {
  (options?: RouteOptions): RouteDefinition<TMethod>;
  url: (options?: RouteOptions) => string;
  form: (options?: RouteOptions) => RouteFormDefinition<TMethod>;
  method: TMethod;
};

export type RouteWithParams<TMethod extends Method> = {
  (args: RouteArgs, options?: RouteOptions): RouteDefinition<TMethod>;
  url: (args: RouteArgs, options?: RouteOptions) => string;
  form: (
    args: RouteArgs,
    options?: RouteOptions,
  ) => RouteFormDefinition<TMethod>;
  method: TMethod;
};

function withQuery(path: string, query?: QueryParams): string {
  if (!query) {
    return path;
  }

  const params = new URLSearchParams();

  for (const [key, value] of Object.entries(query)) {
    if (value === undefined || value === null) {
      continue;
    }

    params.set(
      key,
      typeof value === 'boolean' ? (value ? '1' : '0') : String(value),
    );
  }

  const search = params.toString();

  return search ? `${path}?${search}` : path;
}

function paramValue(param: Param): string {
  return encodeURIComponent(
    typeof param === 'object' ? String(param.id) : String(param),
  );
}

function isParam(args: RouteArgs): args is Param {
  return typeof args !== 'object' || 'id' in args;
}

function fillPath(path: string, args: RouteArgs): string {
  const names = [...path.matchAll(/\{(\w+)\}/g)].map((match) => match[1]);

  const values: Record<string, Param> = Array.isArray(args)
    ? Object.fromEntries(names.map((name, index) => [name, args[index]]))
    : isParam(args)
      ? { [names[0]]: args }
      : args;

  return path.replace(/\{(\w+)\}/g, (_, name: string) =>
    paramValue(values[name]),
  );
}

/**
 * Describe one of the server's routes so pages can link to it, visit it,
 * or submit a form to it without hard-coding its URL and method.
 */
export function route<TMethod extends Method>(
  method: TMethod,
  path: string,
): Route<TMethod> {
  const url = (options?: RouteOptions) => withQuery(path, options?.query);

  return Object.assign(
    (options?: RouteOptions) => ({ url: url(options), method }),
    {
      url,
      form: (options?: RouteOptions) => ({ action: url(options), method }),
      method,
    },
  );
}

/**
 * Describe a route whose path has parameters, such as `/teams/{team}`, which
 * take a key, a model with an `id`, or a list of them in order.
 */
export function routeWithParams<TMethod extends Method>(
  method: TMethod,
  path: string,
): RouteWithParams<TMethod> {
  const url = (args: RouteArgs, options?: RouteOptions) =>
    withQuery(fillPath(path, args), options?.query);

  return Object.assign(
    (args: RouteArgs, options?: RouteOptions) => ({
      url: url(args, options),
      method,
    }),
    {
      url,
      form: (args: RouteArgs, options?: RouteOptions) => ({
        action: url(args, options),
        method,
      }),
      method,
    },
  );
}
