import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import type { TipWall } from "../target/types/tip_wall";
describe("Prueba del Muro", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.TipWall as anchor.Program<TipWall>;
  
  it("¡Inicializa y paga!", async () => {
    const nombreMuro = "Mi Proyecto Urgente";

    // Generar la dirección de la PDA
    const [muroPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("muro_propina"), program.provider.publicKey.toBuffer()],
      program.programId
    );

    // 1. Crear el muro
    await program.methods
      .inicializarMuro(nombreMuro)
      .accounts({
        muroPda: muroPda,
        autor: program.provider.publicKey,
        systemProgram: web3.SystemProgram.programId,
      })
      .rpc();

    console.log("Muro creado en:", muroPda.toBase58());

    // 2. Enviar propina (0.1 SOL)
    const tx = await program.methods
      .enviarPropina(new anchor.BN(100_000_000))
      .accounts({
        muroPda: muroPda,
        autorCuenta: program.provider.publicKey,
        pagador: program.provider.publicKey,
        systemProgram: web3.SystemProgram.programId,
      })
      .rpc();

    const cuenta = await program.account.muroEstado.fetch(muroPda);
    console.log("Total en el muro:", cuenta.total_recibido.toString());
  });
});
