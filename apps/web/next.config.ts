import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // monorepo: packages/ 内のトランスパイル対象
  transpilePackages: ["@my-app/shared-types", "@my-app/i18n"],
};

export default nextConfig;
