import { env } from 'process';

const SERVICE_NAME: string = 'slack-dialog';

export interface Config {
  awsAccountId: string;
  awsRegion: string;
  serviceName: string;
}

export const retrieveConfig = (): Config => {
  const serviceName = SERVICE_NAME;

  const awsAccountId = env.AWS_ACCOUNT_ID;
  if (!awsAccountId) {
    throw new Error('AWS_ACCOUNT_ID is undefined.');
  }

  const awsRegion = env.AWS_REGION || 'us-east-1';

  return {
    awsAccountId,
    awsRegion,
    serviceName,
  };
};
