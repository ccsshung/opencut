import type { ErrorComponentProps } from '@tanstack/react-router'
import { Link } from '@tanstack/react-router'

import { Alert, AlertDescription, AlertTitle } from './ui/alert'
import { Button, buttonVariants } from './ui/button'

function messageOf(error: unknown) {
  if (error instanceof Error) return error.message
  if (typeof error === 'string') return error
  return 'Unknown error'
}

export function RouteError({ error, reset }: ErrorComponentProps) {
  return (
    <main className="flex min-h-svh items-center justify-center p-6">
      <div className="flex w-full max-w-md flex-col gap-3">
        <Alert variant="destructive">
          <AlertTitle>Something went wrong</AlertTitle>
          <AlertDescription>{messageOf(error)}</AlertDescription>
        </Alert>
        <div className="flex gap-2">
          <Button onClick={reset}>Try again</Button>
          <Link to="/" className={buttonVariants({ variant: 'outline' })}>
            Go home
          </Link>
        </div>
      </div>
    </main>
  )
}

export function RouteNotFound() {
  return (
    <main className="flex min-h-svh items-center justify-center p-6">
      <div className="flex w-full max-w-md flex-col gap-3">
        <Alert>
          <AlertTitle>Page not found</AlertTitle>
          <AlertDescription>
            The page you are looking for does not exist.
          </AlertDescription>
        </Alert>
        <Link to="/" className={`${buttonVariants()} self-start`}>
          Go home
        </Link>
      </div>
    </main>
  )
}
