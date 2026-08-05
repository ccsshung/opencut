import { createRouter as createTanStackRouter } from '@tanstack/react-router'
import { RouteError, RouteNotFound } from './components/route-error'
import { routeTree } from './routeTree.gen'

export function getRouter() {
  const router = createTanStackRouter({
    routeTree,
    scrollRestoration: true,
    defaultPreload: 'intent',
    defaultPreloadStaleTime: 0,
    defaultErrorComponent: RouteError,
    defaultNotFoundComponent: RouteNotFound,
    // The router error boundary otherwise discards the error once a fallback
    // renders, leaving no trace of what failed.
    defaultOnCatch: (error, errorInfo) => {
      console.error('Route error boundary caught an error', error, errorInfo)
    },
  })

  return router
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof getRouter>
  }
}
