#!/usr/bin/env node
import * as cdk from 'aws-cdk-lib';
import { CdkStack } from '../lib/cdk-stack';
import { retrieveConfig } from '../lib/config';

const config = retrieveConfig();

const app = new cdk.App();
new CdkStack(
  app,
  `${config.serviceName}-stack`,
  {
    stackName: config.serviceName,
    env: {
      account: config.awsAccountId,
      region: config.awsRegion,
    },
  },
);
