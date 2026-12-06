import Image from "next/image";
import InputPage from "./input/page";
import NavBar from "@/components/nav";

export default function Home() {
  return (
      <main className="flex flex-col min-h-screen bg-amber-50">
        <NavBar />
        <div className="flex justify-center items-center flex-1 px-4 py-8">
          <h1 className="text-7xl text-white bg-red-500"> suck my dick </h1>
        </div>
      </main>
  );
}
