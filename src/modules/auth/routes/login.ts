import { useMutation } from "@tanstack/react-query";
import type { Login } from "../models/Login";
import { API_URL } from "@/global/types/api";
import type { JsonResponse } from "@/global/types/JsonResponse";
import { StatusCodes } from "http-status-codes";
import { notifications } from "@mantine/notifications";
import { useNavigate } from "@/router";

export const useLogin = () => {
  const navigate = useNavigate();

  return useMutation({
    mutationFn: async (body: Login) => {
      const response = await fetch(`${API_URL}/auth/login`, {
        credentials: "include",
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });

      const jsonResponse: JsonResponse<null> = await response.json();
      if (jsonResponse.code === StatusCodes.NOT_FOUND) {
        notifications.show({
          title: "Error",
          message: "User not found",
          color: "red",
        });
        throw jsonResponse;
      }
      if (jsonResponse.code >= 400) throw jsonResponse;
      return jsonResponse.data;
    },
    onSuccess: () => {
      notifications.show({
        title: "Success",
        message: "You have been logged in successfully",
        color: "green",
      });

      navigate("/");
    },
  });
};
