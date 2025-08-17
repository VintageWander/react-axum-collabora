import {
  QueryCache,
  QueryClient,
  QueryClientProvider as ReactQueryClientProvider,
} from "@tanstack/react-query";
import { StatusCodes } from "http-status-codes";
import { useNavigate } from "@/router";
import { useState } from "react";
import type { JsonResponse } from "../types/JsonResponse";

declare module "@tanstack/react-query" {
  interface Register {
    defaultError: JsonResponse;
  }
}

export const QueryClientProvider = ({
  children,
}: {
  children: React.ReactNode;
}) => {
  const navigate = useNavigate();

  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            refetchOnMount: false,
            // Disable retries for 401, 403 and 500 errors to prevent delay
            retry: (failureCount, error) => {
              // Don't retry on 401 (unauthorized), 403 (forbidden) and 500 (internal server error) errors
              if (
                error.code === StatusCodes.UNAUTHORIZED ||
                error.code === StatusCodes.FORBIDDEN ||
                error.code === StatusCodes.INTERNAL_SERVER_ERROR
              ) {
                return false;
              }
              // For other errors, retry up to 3 times (default behavior)
              return failureCount < 3;
            },
          },
          mutations: {
            // Disable retries for mutations on 401, 403 and 500 errors
            retry: (failureCount, error) => {
              if (
                error.code === StatusCodes.UNAUTHORIZED ||
                error.code === StatusCodes.FORBIDDEN ||
                error.code === StatusCodes.INTERNAL_SERVER_ERROR
              ) {
                return false;
              }
              return failureCount < 3;
            },
          },
        },
        queryCache: new QueryCache({
          onError: (error) => {
            if (error.code === StatusCodes.UNAUTHORIZED) {
              navigate("/login");
            }
          },
        }),
      })
  );

  return (
    <ReactQueryClientProvider client={queryClient}>
      {children}
    </ReactQueryClientProvider>
  );
};
