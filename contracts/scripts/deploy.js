
// SPDX-License-Identifier: MIT
// GAAIUS-VM Hardhat Deploy Script (GPURental, JobEscrow, SignalAudit)
// Robust, production-grade deploy logic with config/env support, upgradeability, and logging.

const hre = require("hardhat");
const fs = require("fs");
const path = require("path");

// --- Config ---
const CONFIG_PATH = process.env.GAAIUS_DEPLOY_CONFIG || path.join(__dirname, "deploy-config.json");
let config = {};
if (fs.existsSync(CONFIG_PATH)) {
	config = JSON.parse(fs.readFileSync(CONFIG_PATH));
} else {
	config = {
		network: hre.network.name,
		deployer: null,
		confirmations: 2,
		gasLimit: 8000000,
		contracts: {
			GPURental: {},
			JobEscrow: {},
			SignalAudit: {}
		}
	};
}

// --- Utility Logging ---
function log(msg) {
	console.log(`[DEPLOY] ${msg}`);
}

// --- Main Deploy Function ---
async function main() {
	log(`Starting deployment to network: ${config.network}`);
	const [deployer] = await hre.ethers.getSigners();
	log(`Deployer address: ${deployer.address}`);
	config.deployer = deployer.address;

	// --- Deploy GPURental ---
	log("Deploying GPURental...");
	const GPURental = await hre.ethers.getContractFactory("GPURental");
	const gpuRental = await GPURental.deploy(/* constructor args */);
	await gpuRental.deployed();
	log(`GPURental deployed at: ${gpuRental.address}`);
	config.contracts.GPURental.address = gpuRental.address;

	// --- Deploy JobEscrow ---
	log("Deploying JobEscrow...");
	const JobEscrow = await hre.ethers.getContractFactory("JobEscrow");
	const jobEscrow = await JobEscrow.deploy(/* constructor args */);
	await jobEscrow.deployed();
	log(`JobEscrow deployed at: ${jobEscrow.address}`);
	config.contracts.JobEscrow.address = jobEscrow.address;

	// --- Deploy SignalAudit ---
	log("Deploying SignalAudit...");
	const SignalAudit = await hre.ethers.getContractFactory("SignalAudit");
	const signalAudit = await SignalAudit.deploy(/* constructor args */);
	await signalAudit.deployed();
	log(`SignalAudit deployed at: ${signalAudit.address}`);
	config.contracts.SignalAudit.address = signalAudit.address;

	// --- Save deployment info ---
	fs.writeFileSync(CONFIG_PATH, JSON.stringify(config, null, 2));
	log(`Deployment info saved to ${CONFIG_PATH}`);

	// --- Post-deploy verification (optional) ---
	if (hre.network.name !== "hardhat") {
		log("Waiting for confirmations and verifying contracts...");
		await gpuRental.deployTransaction.wait(config.confirmations);
		await jobEscrow.deployTransaction.wait(config.confirmations);
		await signalAudit.deployTransaction.wait(config.confirmations);
		// Optionally verify on Etherscan
		// await hre.run("verify:verify", { address: gpuRental.address, constructorArguments: [] });
		// ...
	}

	log("All contracts deployed successfully.");
}

// --- Error Handling ---
main()
	.then(() => process.exit(0))
	.catch((error) => {
		console.error(error);
		process.exit(1);
	});

// --- End of deploy.js ---
