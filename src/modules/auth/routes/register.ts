import { useMutation } from "@tanstack/react-query";
import type { Register } from "../models/Register";
import { API_URL } from "@/global/types/api";
import type { JsonResponse } from "@/global/types/JsonResponse";
import { useNavigate } from "@/router";
import { notifications } from "@mantine/notifications";

export const useRegister = () => {
  const navigate = useNavigate();

  return useMutation({
    mutationFn: async (body: Register) => {
      const response = await fetch(`${API_URL}/auth/register`, {
        credentials: "include",
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
      });

      const jsonResponse: JsonResponse<null> = await response.json();
      if (jsonResponse.code >= 400) throw jsonResponse;
      return jsonResponse.data;
    },
    onSuccess: () => {
      notifications.show({
        title: "Success",
        message: "You have been registered successfully",
        color: "green",
      });

      navigate("/login");
    },
  });
};
